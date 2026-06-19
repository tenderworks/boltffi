use std::path::PathBuf;

use serde::{Deserialize, Serialize};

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
}
