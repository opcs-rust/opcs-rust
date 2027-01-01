# 面向 Rust 的 OPCS-4

使用零依赖的 Rust crate 解析、定位和检查英国手术操作编码。

OPCS-4（OPCS 干预和操作分类）是英国的临床编码标准，在整个 NHS 中用于记录手术、操作和干预，服务于医院报告、服务规划和资金分配。`opcs` crate 可解析并验证 OPCS-4 编码，将其归入相应章节，并依据《国家临床编码标准》检查编码序列。

## 仅含代码

本项目不包含任何 OPCS-4 分类内容。分类表（Tabular List）和编码标题由 NHS England 发布：请按其条款从 TRUD 下载发布版本，并使用 `Classification::from_reader` 加载。

## 功能

- **编码：** 解析 `H22.9`、`H229` 以及 `H22` 等类目，并返回带类型的错误；识别 `.8`（其他特指）和 `.9`（未特指）。
- **章节：** 全部 24 个章节、其公布的范围，以及每个溢出类目 `O` 所属的章节。参见[章节](章节/)。
- **序列检查：** 依据下列规则检查一次诊疗的编码，每项发现都会引用对应的标准。
- **标准：** 《国家临床编码标准 OPCS-4（2026）》标准索引中的全部 171 个标识符。
- **发布文件加载器：** 从您自己的 OPCS-4 发布文件中加载编码标题。
- **安全设计：** 零依赖、无 `unsafe` 代码，且对任何输入都不会 panic。

## 序列检查

| 标准 | 检查 |
|---|---|
| `PRule 7` | 第 Y 章和第 Z 章的编码只能用于次要位置。 |
| `PGCS14` | 同一操作中，Y 章编码必须排在 Z 章编码之前。同一组中若 Y 排在 Z 之后，检查器会发出警告。组织采集和活检编码会开启新的 Y–Z 序列。 |
| `PGCS16` | “conversion from”编码（`.0`）不得位于首位。 |
| `PRule 5` | 只有主类目可以使用 .8 或 .9。 |
| `PRule 6` | 不得使用已停用的编码和类目。 |
| `Appendix 1` | 已暂停的网片手术会被标记，需与负责的顾问医师确认。 |
| `PCSZ2` | 第 K 章（心脏）操作不得另加 Z94 侧别编码。 |

## 快速开始

0.6.2 版使用 OPCS-4.11。0.1.0 版使用 OPCS-4.10。

```sh
cargo add opcs
```

```rust
use opcs::{check_sequence_str, Chapter, Code, Rule};

// O29 是第 W 章的溢出类目。
let code: Code = "O29.1".parse()?;
assert_eq!(code.chapter(), Some(Chapter::W));

// 侧别编码绝不能排在首位（PRule 7）。
let findings = check_sequence_str(&["Z94.2", "M10.4"]).map_err(|(_, e)| e)?;
assert_eq!(findings[0].rule, Rule::SubsidiaryInPrimaryPosition);
```

## 安装命令行工具

使用包管理器安装 `opcs` 命令，或从[发布页面](https://github.com/opcs-rust/opcs-rust/releases)下载。

```sh
brew install opcs-rust/tap/opcs   # macOS 和 Linux
winget install opcs               # Windows
choco install opcs                # Windows
cargo install opcs-cli            # 任何平台，需要 Rust
```

在 Debian 或 Ubuntu（amd64 和 arm64）上，从 [apt 软件源](https://github.com/opcs-rust/apt)安装：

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

winget 软件包[正在等待 Microsoft 审核](https://github.com/microsoft/winget-pkgs/pull/515228)。在获得批准之前，请使用 Chocolatey 或发布页面上的 Windows 压缩包。

## 模拟数据与命令行

`opcs` crate 重新导出 `opcs-core` 中的逻辑。`fake` 特性提供用于测试和演示的合成诊疗记录；其中的代码可能并不存在于任何发布版本中。`opcs` 命令由 `opcs-cli` 提供。

```sh
cargo add opcs --features fake
opcs fake --count 3 --seed 42
```

## 了解更多

- [GitHub 上的源代码](https://github.com/opcs-rust/opcs-rust)
- [项目规范](https://github.com/opcs-rust/opcs-rust/blob/main/spec/README.md)
- [《国家临床编码标准 OPCS-4（2026）》，NHS England（PDF，英文）](https://classbrowser.nhs.uk/ref_books/OPCS-4.11_NCCS-2026.pdf)
