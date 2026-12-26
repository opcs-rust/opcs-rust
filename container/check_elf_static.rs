//! Standalone ELF64 static-linkage verifier for container builds.
//!
//! Compiled directly with `rustc --edition 2024` (no `Cargo.toml` in
//! `container/` so workspace discovery scripts ignore this directory).
//! Verifies that an executable built for `FROM scratch` is ELF64
//! little-endian, matches the expected `e_machine`, has no `PT_INTERP`
//! dynamic loader, and has no `DT_NEEDED`, `DT_RPATH`, or `DT_RUNPATH`
//! entries in any `PT_DYNAMIC` segment (static-PIE `ET_DYN` produced by
//! musl `rcrt1.o` is allowed because it self-relocates without a loader).
#![forbid(unsafe_code)]

use std::fs;
use std::process::ExitCode;

const ELF_MAGIC: &[u8; 4] = b"\x7fELF";
const ELFCLASS64: u8 = 2;
const ELFDATA2LSB: u8 = 1;
const ET_EXEC: u16 = 2;
const ET_DYN: u16 = 3;
const PT_DYNAMIC: u32 = 2;
const PT_INTERP: u32 = 3;
const DT_NULL: u64 = 0;
const DT_NEEDED: u64 = 1;
const DT_RPATH: u64 = 15;
const DT_RUNPATH: u64 = 29;
const ELF64_EHDR_SIZE: usize = 64;
const ELF64_PHDR_MIN_SIZE: usize = 56;
const ELF64_DYN_SIZE: usize = 16;

fn read_u16_le(bytes: &[u8], offset: usize) -> Result<u16, String> {
    let end = offset
        .checked_add(2)
        .ok_or_else(|| "offset overflow reading u16".to_owned())?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| format!("truncated ELF reading u16 at offset {offset}"))?;
    let arr: [u8; 2] = slice
        .try_into()
        .map_err(|_| format!("invalid u16 slice length at offset {offset}"))?;
    Ok(u16::from_le_bytes(arr))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| "offset overflow reading u32".to_owned())?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| format!("truncated ELF reading u32 at offset {offset}"))?;
    let arr: [u8; 4] = slice
        .try_into()
        .map_err(|_| format!("invalid u32 slice length at offset {offset}"))?;
    Ok(u32::from_le_bytes(arr))
}

fn read_u64_le(bytes: &[u8], offset: usize) -> Result<u64, String> {
    let end = offset
        .checked_add(8)
        .ok_or_else(|| "offset overflow reading u64".to_owned())?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| format!("truncated ELF reading u64 at offset {offset}"))?;
    let arr: [u8; 8] = slice
        .try_into()
        .map_err(|_| format!("invalid u64 slice length at offset {offset}"))?;
    Ok(u64::from_le_bytes(arr))
}

fn check_dynamic_segment(bytes: &[u8], p_offset: u64, p_filesz: u64) -> Result<(), String> {
    if p_filesz == 0 {
        return Ok(());
    }
    let start = usize::try_from(p_offset)
        .map_err(|_| format!("PT_DYNAMIC p_offset {p_offset} does not fit usize"))?;
    let size = usize::try_from(p_filesz)
        .map_err(|_| format!("PT_DYNAMIC p_filesz {p_filesz} does not fit usize"))?;
    let end = start
        .checked_add(size)
        .ok_or_else(|| "PT_DYNAMIC segment offset overflow".to_owned())?;
    let segment = bytes
        .get(start..end)
        .ok_or_else(|| "PT_DYNAMIC segment extends past end of file".to_owned())?;

    let mut pos: usize = 0;
    let mut saw_null = false;
    while let Some(next) = pos.checked_add(ELF64_DYN_SIZE) {
        if next > segment.len() {
            break;
        }
        let d_tag = read_u64_le(segment, pos)?;
        match d_tag {
            DT_NULL => {
                saw_null = true;
                break;
            }
            DT_NEEDED => {
                return Err("dynamic dependency detected: PT_DYNAMIC contains DT_NEEDED".to_owned());
            }
            DT_RPATH => {
                return Err("dynamic search path detected: PT_DYNAMIC contains DT_RPATH".to_owned());
            }
            DT_RUNPATH => {
                return Err(
                    "dynamic search path detected: PT_DYNAMIC contains DT_RUNPATH".to_owned(),
                );
            }
            _ => {}
        }
        pos = next;
    }

    if !saw_null {
        return Err("PT_DYNAMIC segment is missing terminating DT_NULL entry".to_owned());
    }
    Ok(())
}

/// Verify that `bytes` is a statically linked (or static-PIE) little-endian
/// ELF64 executable for `expected_machine` (`62` for `x86_64`, `183` for `aarch64`).
pub fn verify_static_elf64(bytes: &[u8], expected_machine: u16) -> Result<(), String> {
    if bytes.len() < ELF64_EHDR_SIZE {
        return Err(format!(
            "file too short for ELF64 header: {} bytes",
            bytes.len()
        ));
    }
    if bytes.get(0..4) != Some(ELF_MAGIC.as_slice()) {
        return Err("missing ELF magic header".to_owned());
    }
    let ei_class = bytes.get(4).copied().ok_or_else(|| "missing EI_CLASS".to_owned())?;
    if ei_class != ELFCLASS64 {
        return Err(format!("expected ELF64 (EI_CLASS=2), got {ei_class}"));
    }
    let ei_data = bytes.get(5).copied().ok_or_else(|| "missing EI_DATA".to_owned())?;
    if ei_data != ELFDATA2LSB {
        return Err(format!(
            "expected little-endian ELF (EI_DATA=1), got {ei_data}"
        ));
    }

    let e_type = read_u16_le(bytes, 16)?;
    if e_type != ET_EXEC && e_type != ET_DYN {
        return Err(format!(
            "expected ET_EXEC (2) or ET_DYN (3), got e_type={e_type}"
        ));
    }

    let e_machine = read_u16_le(bytes, 18)?;
    if e_machine != expected_machine {
        return Err(format!(
            "unexpected e_machine: expected {expected_machine}, got {e_machine}"
        ));
    }

    let e_phoff = usize::try_from(read_u64_le(bytes, 32)?)
        .map_err(|_| "e_phoff does not fit usize".to_owned())?;
    let e_phentsize = usize::from(read_u16_le(bytes, 54)?);
    if e_phentsize < ELF64_PHDR_MIN_SIZE {
        return Err(format!(
            "e_phentsize too small for ELF64 program header: {e_phentsize}"
        ));
    }
    let e_phnum = usize::from(read_u16_le(bytes, 56)?);
    if e_phnum == 0 {
        return Err("ELF has zero program headers".to_owned());
    }

    for idx in 0..e_phnum {
        let step = idx
            .checked_mul(e_phentsize)
            .ok_or_else(|| "program header offset overflow".to_owned())?;
        let ph_offset = e_phoff
            .checked_add(step)
            .ok_or_else(|| "program header offset overflow".to_owned())?;
        let ph_end = ph_offset
            .checked_add(e_phentsize)
            .ok_or_else(|| "program header end overflow".to_owned())?;
        let ph = bytes
            .get(ph_offset..ph_end)
            .ok_or_else(|| format!("program header {idx} extends past end of file"))?;

        let p_type = read_u32_le(ph, 0)?;
        if p_type == PT_INTERP {
            return Err("dynamic loader detected: program headers contain PT_INTERP".to_owned());
        }
        if p_type == PT_DYNAMIC {
            let p_offset = read_u64_le(ph, 8)?;
            let p_filesz = read_u64_le(ph, 32)?;
            check_dynamic_segment(bytes, p_offset, p_filesz)?;
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("usage: check-elf-static <elf-path> <expected-e-machine>");
        return ExitCode::from(64);
    }
    let path = &args[0];
    let expected_machine: u16 = match args[1].parse() {
        Ok(m) => m,
        Err(err) => {
            eprintln!("error: invalid e_machine '{}': {err}", args[1]);
            return ExitCode::from(64);
        }
    };
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(err) => {
            eprintln!("error: failed to read '{path}': {err}");
            return ExitCode::from(2);
        }
    };
    match verify_static_elf64(&bytes, expected_machine) {
        Ok(()) => {
            println!("static-elf-ok: {path} (e_machine={expected_machine})");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {path}: {err}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EM_X86_64: u16 = 62;
    const EM_AARCH64: u16 = 183;
    const PT_LOAD: u32 = 1;
    const DT_RELA: u64 = 7;

    fn build_elf(e_type: u16, e_machine: u16, phdrs: &[(u32, &[u8])]) -> Vec<u8> {
        let mut out = vec![0_u8; ELF64_EHDR_SIZE];
        out[0..4].copy_from_slice(ELF_MAGIC);
        out[4] = ELFCLASS64;
        out[5] = ELFDATA2LSB;
        out[6] = 1; // EV_CURRENT
        out[16..18].copy_from_slice(&e_type.to_le_bytes());
        out[18..20].copy_from_slice(&e_machine.to_le_bytes());
        out[20..24].copy_from_slice(&1_u32.to_le_bytes());
        out[32..40].copy_from_slice(&u64::try_from(ELF64_EHDR_SIZE).unwrap().to_le_bytes());
        out[52..54].copy_from_slice(&u16::try_from(ELF64_EHDR_SIZE).unwrap().to_le_bytes());
        out[54..56].copy_from_slice(&u16::try_from(ELF64_PHDR_MIN_SIZE).unwrap().to_le_bytes());
        let phnum = u16::try_from(phdrs.len()).unwrap();
        out[56..58].copy_from_slice(&phnum.to_le_bytes());

        let ph_table_size = phdrs.len().checked_mul(ELF64_PHDR_MIN_SIZE).unwrap();
        out.resize(ELF64_EHDR_SIZE.checked_add(ph_table_size).unwrap(), 0);

        for (i, (p_type, data)) in phdrs.iter().enumerate() {
            let p_offset = u64::try_from(out.len()).unwrap();
            let p_filesz = u64::try_from(data.len()).unwrap();
            out.extend_from_slice(data);

            let base = ELF64_EHDR_SIZE
                .checked_add(i.checked_mul(ELF64_PHDR_MIN_SIZE).unwrap())
                .unwrap();
            let end4 = base.checked_add(4).unwrap();
            let off_start = base.checked_add(8).unwrap();
            let off_end = base.checked_add(16).unwrap();
            let sz_start = base.checked_add(32).unwrap();
            let sz_end = base.checked_add(40).unwrap();
            out[base..end4].copy_from_slice(&p_type.to_le_bytes());
            out[off_start..off_end].copy_from_slice(&p_offset.to_le_bytes());
            out[sz_start..sz_end].copy_from_slice(&p_filesz.to_le_bytes());
        }
        out
    }

    fn dyn_entry(tag: u64, val: u64) -> [u8; 16] {
        let mut out = [0_u8; 16];
        out[0..8].copy_from_slice(&tag.to_le_bytes());
        out[8..16].copy_from_slice(&val.to_le_bytes());
        out
    }

    #[test]
    fn static_exec_without_interp_or_dynamic_passes() {
        let elf = build_elf(ET_EXEC, EM_X86_64, &[(PT_LOAD, b"\x90\x90")]);
        assert!(verify_static_elf64(&elf, EM_X86_64).is_ok());
    }

    #[test]
    fn static_pie_with_rela_and_null_passes() {
        let mut dynamic = Vec::new();
        dynamic.extend_from_slice(&dyn_entry(DT_RELA, 0x1000));
        dynamic.extend_from_slice(&dyn_entry(DT_NULL, 0));
        let elf = build_elf(
            ET_DYN,
            EM_AARCH64,
            &[(PT_LOAD, b"ok"), (PT_DYNAMIC, &dynamic)],
        );
        assert!(verify_static_elf64(&elf, EM_AARCH64).is_ok());
    }

    #[test]
    fn dynamic_binary_with_pt_interp_fails() {
        let elf = build_elf(ET_DYN, EM_X86_64, &[(PT_INTERP, b"/lib64/ld-linux.so.2\0")]);
        let err = verify_static_elf64(&elf, EM_X86_64).unwrap_err();
        assert!(err.contains("PT_INTERP"), "unexpected error: {err}");
    }

    #[test]
    fn dynamic_binary_with_dt_needed_fails() {
        let mut dynamic = Vec::new();
        dynamic.extend_from_slice(&dyn_entry(DT_NEEDED, 42));
        dynamic.extend_from_slice(&dyn_entry(DT_NULL, 0));
        let elf = build_elf(ET_DYN, EM_X86_64, &[(PT_DYNAMIC, &dynamic)]);
        let err = verify_static_elf64(&elf, EM_X86_64).unwrap_err();
        assert!(err.contains("DT_NEEDED"), "unexpected error: {err}");
    }

    #[test]
    fn wrong_e_machine_fails() {
        let elf = build_elf(ET_EXEC, EM_AARCH64, &[(PT_LOAD, b"ok")]);
        let err = verify_static_elf64(&elf, EM_X86_64).unwrap_err();
        assert!(err.contains("e_machine"), "unexpected error: {err}");
    }
}
