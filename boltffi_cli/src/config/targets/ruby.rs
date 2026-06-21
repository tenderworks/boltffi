use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RubyGemPlatform {
    #[serde(rename = "current")]
    Current,
    #[serde(rename = "arm64-darwin")]
    Arm64Darwin,
    #[serde(rename = "x86_64-darwin")]
    X86_64Darwin,
    #[serde(rename = "x86_64-linux-gnu")]
    X86_64LinuxGnu,
    #[serde(rename = "aarch64-linux-gnu")]
    Aarch64LinuxGnu,
    #[serde(rename = "x86_64-linux-musl")]
    X86_64LinuxMusl,
    #[serde(rename = "aarch64-linux-musl")]
    Aarch64LinuxMusl,
}

impl RubyGemPlatform {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Arm64Darwin => "arm64-darwin",
            Self::X86_64Darwin => "x86_64-darwin",
            Self::X86_64LinuxGnu => "x86_64-linux-gnu",
            Self::Aarch64LinuxGnu => "aarch64-linux-gnu",
            Self::X86_64LinuxMusl => "x86_64-linux-musl",
            Self::Aarch64LinuxMusl => "aarch64-linux-musl",
        }
    }
}

impl std::str::FromStr for RubyGemPlatform {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "current" => Ok(Self::Current),
            "arm64-darwin" => Ok(Self::Arm64Darwin),
            "x86_64-darwin" => Ok(Self::X86_64Darwin),
            "x86_64-linux-gnu" => Ok(Self::X86_64LinuxGnu),
            "aarch64-linux-gnu" => Ok(Self::Aarch64LinuxGnu),
            "x86_64-linux-musl" => Ok(Self::X86_64LinuxMusl),
            "aarch64-linux-musl" => Ok(Self::Aarch64LinuxMusl),
            _ => Err(format!(
                "invalid Ruby platform: '{}'. Supported: current, arm64-darwin, x86_64-darwin, x86_64-linux-gnu, aarch64-linux-gnu, x86_64-linux-musl, aarch64-linux-musl",
                s
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RubyGemPackConfig {
    pub output: Option<PathBuf>,
    pub targets: Option<Vec<RubyGemPlatform>>,
    pub glibc_version: Option<String>,
    pub cargo_zigbuild: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct RubyConfig {
    #[serde(default)]
    pub enabled: bool,
    pub output: Option<PathBuf>,  // default: "dist/ruby"
    pub gem_name: Option<String>, // default: crate name with - separators
    /// Future: emit ZJIT leaf-function hints in the C extension.
    /// Default false until FFX metadata is implemented.
    #[serde(default)]
    pub zjit_hints: bool,
    /// Emit `rb_ext_ractor_safe(true)` in `Init_`, declaring the extension safe
    /// to call from any Ractor. Opt-in: it asserts the bound Rust crate has no
    /// unsynchronized global mutable state, which BoltFFI cannot verify.
    #[serde(default)]
    pub ractor_safe: bool,
    #[serde(default, alias = "pack")]
    pub gem: RubyGemPackConfig,
}
