# OPCS-4 ar gyfer Rust

Dosrannu, lleoli a gwirio codau triniaethau'r DU gyda crate Rust heb unrhyw ddibyniaethau.

OPCS-4, sef Dosbarthiad OPCS o Ymyriadau a Thriniaethau, yw safon codio clinigol y DU a ddefnyddir ledled y GIG i gofnodi llawdriniaethau, triniaethau ac ymyriadau ar gyfer adrodd gan ysbytai, cynllunio gwasanaethau a chyllid. Mae'r crate `opcs` yn dosrannu ac yn dilysu codau OPCS-4, yn eu gosod yn eu penodau, ac yn gwirio dilyniannau o godau yn erbyn y Safonau Codio Clinigol Cenedlaethol.

## Cod yn unig

Nid yw'r prosiect hwn yn cynnwys unrhyw gynnwys o ddosbarthiad OPCS-4. NHS England sy'n cyhoeddi'r Rhestr Dablaidd (Tabular List) a theitlau'r codau: lawrlwythwch ryddhad o TRUD o dan ei delerau ei hun, a'i lwytho gyda `Classification::from_reader`.

## Nodweddion

- **Codau:** dosrannu `H22.9`, `H229` a chategorïau fel `H22`, gyda gwallau wedi'u teipio; adnabod `.8` (arall penodedig) a `.9` (amhenodol).
- **Penodau:** pob un o'r 24 pennod, eu hystodau cyhoeddedig, a'r bennod y mae pob categori gorlif `O` yn perthyn iddi. Gweler [Penodau](penodau/).
- **Gwiriadau dilyniant:** gwirio codau cyfnod gofal yn erbyn y rheolau isod, gyda phob canfyddiad yn dyfynnu ei safon.
- **Safonau:** pob un o'r 171 dynodydd ym Mynegai Safonau'r Safonau Codio Clinigol Cenedlaethol OPCS-4 (2026).
- **Llwythwr rhyddhad:** llwytho teitlau codau o'ch ffeil rhyddhad OPCS-4 eich hun.
- **Diogel o ran dyluniad:** dim dibyniaethau, dim cod `unsafe`, a dim panig ar unrhyw fewnbwn.

## Gwiriadau dilyniant

| Safon | Gwiriad |
|---|---|
| `PRule 7` | Dim ond mewn safle eilaidd y caiff codau Pennod Y a Z eu codio. |
| `PGCS14` | Ar gyfer yr un driniaeth, rhaid i Y ddod cyn Z. Mae’r gwiriwr yn rhybuddio pan fydd Y yn dilyn Z mewn grŵp. Mae codau cynaeafu meinwe a biopsi yn dechrau dilyniant Y–Z newydd. |
| `PGCS16` | Ni ddaw cod “conversion from” (`.0`) byth yn gyntaf. |
| `PRule 5` | Dim ond y prif gategori a all ddefnyddio .8 neu .9. |
| `PRule 6` | Ni ddylid defnyddio codau a chategorïau sydd wedi'u hymddeol. |
| `Appendix 1` | Caiff triniaethau rhwyll sydd wedi'u hoedi eu nodi i'w cadarnhau gyda'r ymgynghorydd cyfrifol. |
| `PCSZ2` | Dim cod ochroldeb Z94 yn ychwanegol at driniaethau Pennod K (Y Galon). |

## Cychwyn cyflym

Mae fersiwn 0.6.2 yn defnyddio OPCS-4.11. Mae fersiwn 0.1.0 yn defnyddio OPCS-4.10.

```sh
cargo add opcs
```

```rust
use opcs::{check_sequence_str, Chapter, Code, Rule};

// Mae O29 yn gategori gorlif ym Mhennod W.
let code: Code = "O29.1".parse()?;
assert_eq!(code.chapter(), Some(Chapter::W));

// Rhaid i god ochroldeb beidio byth â dod yn gyntaf (PRule 7).
let findings = check_sequence_str(&["Z94.2", "M10.4"]).map_err(|(_, e)| e)?;
assert_eq!(findings[0].rule, Rule::SubsidiaryInPrimaryPosition);
```

## Gosod y llinell orchymyn

Gosodwch y gorchymyn `opcs` gyda rheolwr pecynnau, neu lawrlwythwch ef o [dudalen y rhyddhadau](https://github.com/opcs-rust/opcs-rust/releases).

```sh
brew install opcs-rust/tap/opcs   # macOS a Linux
winget install opcs               # Windows
choco install opcs                # Windows
cargo install opcs-cli            # unrhyw blatfform, gyda Rust
```

Ar Debian neu Ubuntu (amd64 ac arm64), gosodwch o'r [ystorfa apt](https://github.com/opcs-rust/apt):

```sh
(
  set -e
  key=$(mktemp)
  trap 'rm -f "$key"' EXIT
  curl -fsSL https://opcs-rust.github.io/apt/opcs-archive-keyring.gpg -o "$key"
  echo "1aca580c99dd89b45fde9fb3adbd85852506b1c8d70f0cb80db3a5a684e9eca3  $key" | sha256sum -c -
  sudo install -m 0644 "$key" /usr/share/keyrings/opcs-archive-keyring.gpg
  echo "deb [signed-by=/usr/share/keyrings/opcs-archive-keyring.gpg] https://opcs-rust.github.io/apt stable main" |
    sudo tee /etc/apt/sources.list.d/opcs.list
  sudo apt update
  sudo apt install opcs
)
```

Mae'r pecyn winget [yn aros am adolygiad Microsoft](https://github.com/microsoft/winget-pkgs/pull/515228). Nes iddo gael ei dderbyn, defnyddiwch Chocolatey neu'r archif Windows o dudalen y rhyddhadau.

## Data ffug a'r llinell orchymyn

Mae'r crate `opcs` yn ail-allforio ei resymeg o `opcs-core`. Mae'r nodwedd `fake` yn ychwanegu episodau synthetig ar gyfer profion ac arddangosiadau; efallai nad yw eu codau'n bodoli mewn unrhyw ryddhad. Daw'r gorchymyn `opcs` o `opcs-cli`.

```sh
cargo add opcs --features fake
opcs fake --count 3 --seed 42
```

## Dysgu mwy

- [Cod ffynhonnell ar GitHub](https://github.com/opcs-rust/opcs-rust)
- [Manyleb y prosiect](https://github.com/opcs-rust/opcs-rust/blob/main/spec/README.md)
- [Safonau Codio Clinigol Cenedlaethol OPCS-4 (2026), NHS England (PDF, Saesneg)](https://classbrowser.nhs.uk/ref_books/OPCS-4.11_NCCS-2026.pdf)
