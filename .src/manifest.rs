//! What a Module declares about itself.
//!
//! Arrived from the platform repository's `src/contracts.rs` on 2026-08-26.
//! `ModuleKind` did not come with it: ADR-0012 clause 5 removes it, and the
//! descriptor carries the module name as a string instead. Five kinds could not
//! describe seventeen traits, which is the whole reason that clause exists.
//!
//! A third party's module builds against these types, so each choice is an
//! enum, never two `Option`s or a `bool`, and an enum Xmip may grow is
//! `#[non_exhaustive]`, so a new case does not break a third party's `match`
//! (rust-style.md section 7d). The TOML each reads and writes is the shape it
//! always was: `library_path`, `executable_path` and `symbol` in the
//! entrypoint's table, `true` or `false` for the flags.

use serde::{Deserialize, Serialize};

/// Name and version. The kind is deliberately absent — see the module note.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleIdentity {
    /// What the Module is called: `file`.
    pub name: String,
    /// Its own version, which the configuration pins.
    pub version: String,
}

/// What language or host the implementation actually runs in.
///
/// This is not a license or a trust statement, only a loading fact: it tells
/// the host which loader to use and whether a bridge process is needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum ExecutionHostKind {
    /// `native-rust`: Rust, compiled to a native library.
    NativeRust,
    /// `dot-net`: an assembly the .NET runtime runs.
    DotNet,
    /// `java`: classes a Java virtual machine runs.
    Java,
    /// `python`: a script the Python interpreter runs.
    Python,
    /// `c-abi`: a native library in any language, behind `xmip_module.h`.
    CAbi,
    /// `go`: Go, compiled to native code.
    Go,
    /// `power-shell`: a script PowerShell runs.
    PowerShell,
    /// `bash`: a script Bash runs.
    Bash,
}

impl ExecutionHostKind {
    /// Every host, in the order the manifest's reader lists them.
    pub const ALL: [Self; 8] = [
        Self::NativeRust,
        Self::DotNet,
        Self::Java,
        Self::Python,
        Self::CAbi,
        Self::Go,
        Self::PowerShell,
        Self::Bash,
    ];

    /// Its word, as the manifest writes it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::NativeRust => "native-rust",
            Self::DotNet => "dot-net",
            Self::Java => "java",
            Self::Python => "python",
            Self::CAbi => "c-abi",
            Self::Go => "go",
            Self::PowerShell => "power-shell",
            Self::Bash => "bash",
        }
    }
}

/// Whether a capability must run in a Host Service the operator trusts:
/// `trusted_required = true` in the manifest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum Trusted {
    /// It runs only in a trusted Host Service.
    Required,
    /// Any Host Service of its kind may run it.
    NotRequired,
}

impl From<bool> for Trusted {
    fn from(required: bool) -> Self {
        if required {
            Self::Required
        } else {
            Self::NotRequired
        }
    }
}

impl From<Trusted> for bool {
    fn from(trusted: Trusted) -> Self {
        trusted == Trusted::Required
    }
}

/// Whether a Module or a unit says it works offline: `offline = true` in
/// the manifest. The owner, 2026-10-22: *We can only use standards, code and
/// compiled units that explicitly work offline! The offline units may be
/// updated, but on the end user's request, after a review.* Only
/// [`Offline::Works`] is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum Offline {
    /// It says it works offline.
    Works,
    /// It does not say so, and is refused.
    NotDeclared,
}

impl From<bool> for Offline {
    fn from(works: bool) -> Self {
        if works {
            Self::Works
        } else {
            Self::NotDeclared
        }
    }
}

impl From<Offline> for bool {
    fn from(offline: Offline) -> Self {
        offline == Offline::Works
    }
}

/// One capability a Module claims, and the conditions it claims it under.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleCapability {
    /// The capability claimed, as the manifest writes it: `transport:file`.
    pub capability: String,
    /// What the implementation of it runs in.
    pub execution_host: ExecutionHostKind,
    /// Whether it must run in a trusted Host Service: `trusted_required`.
    #[serde(rename = "trusted_required")]
    pub trusted: Trusted,
}

/// What a Module declares about itself, `[modules.manifest]` in a
/// configuration: who it is, what it claims, where its code is, and its units.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleManifest {
    /// Its name and version.
    pub identity: ModuleIdentity,
    /// The capabilities it claims, each with the conditions it claims it under.
    pub capabilities: Vec<ModuleCapability>,
    /// Where the loader finds its code.
    pub entrypoint: ModuleEntrypoint,
    /// That the module works offline, said explicitly. Its version, in
    /// `identity`, is what the configuration pins.
    pub offline: Offline,
    /// The compiled units it provides, each a function a step entry calls
    /// (`crate::unit`, ADR-0066 amendment 2026-10-22); none for a Module
    /// that is a technology alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub units: Vec<crate::unit::ModuleUnit>,
}

/// Where the loader finds the code: one choice, so one enum.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "EntrypointTable", into = "EntrypointTable")]
#[non_exhaustive]
pub enum ModuleEntrypoint {
    /// Nothing to load: the host holds the Module in itself, as a node holds
    /// the standard module, or the manifest names no code.
    Nothing,
    /// A library opened in process, and the symbol it names, where it names
    /// one; the header allows only its own (`crate::XMIP_ENTRYPOINT`).
    Library {
        /// The library's path: `library_path`.
        path: String,
        /// The symbol it names: `symbol`; none where it names none.
        symbol: Option<String>,
    },
    /// An executable that runs beside the host.
    Executable {
        /// The executable's path: `executable_path`.
        path: String,
    },
}

impl ModuleEntrypoint {
    /// The library it names, where it names one.
    #[must_use]
    pub fn library(&self) -> Option<&str> {
        match self {
            Self::Library { path, .. } => Some(path),
            Self::Nothing | Self::Executable { .. } => None,
        }
    }
}

/// The entrypoint as the manifest's TOML writes it: three keys, of which a
/// library's path is read first, then an executable's, as the loader always
/// read them.
#[derive(Default, Deserialize, Serialize)]
struct EntrypointTable {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    library_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    executable_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    symbol: Option<String>,
}

impl From<EntrypointTable> for ModuleEntrypoint {
    fn from(table: EntrypointTable) -> Self {
        match (table.library_path, table.executable_path) {
            (Some(path), _) if !path.trim().is_empty() => Self::Library {
                path,
                symbol: table.symbol,
            },
            (_, Some(path)) => Self::Executable { path },
            _ => Self::Nothing,
        }
    }
}

impl From<ModuleEntrypoint> for EntrypointTable {
    fn from(entrypoint: ModuleEntrypoint) -> Self {
        match entrypoint {
            ModuleEntrypoint::Nothing => Self::default(),
            ModuleEntrypoint::Library { path, symbol } => Self {
                library_path: Some(path),
                symbol,
                ..Self::default()
            },
            ModuleEntrypoint::Executable { path } => Self {
                executable_path: Some(path),
                ..Self::default()
            },
        }
    }
}

/// An Extension a Work Process needs: a utility capability, verified as a
/// node starts and loaded only when an artifact references it
/// (`terminology.md`, *Module, Handler and Extension*).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionManifest {
    /// What the Extension is called.
    pub name: String,
    /// Its version.
    pub version: String,
    /// What it runs in.
    pub execution_host: ExecutionHostKind,
    /// Where its code is, and what to call or run there.
    pub entrypoint: ExtensionEntrypoint,
    /// The capabilities it requires, by name.
    pub required_capabilities: Vec<String>,
}

/// Where an Extension's code is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionEntrypoint {
    /// The path to its code.
    pub path: String,
    /// The symbol to call in a library or the command to run, where it names one.
    pub symbol_or_command: Option<String>,
}

/// The one thing every Module is.
///
/// Nothing else is declared here. ADR-0012 clause 6 gives each core module its
/// own trait, versioned on its own schedule, so `Transport` lives in the
/// transport module and not in the binding crate.
pub trait Module: Send + Sync {
    /// What the Module declares about itself.
    fn manifest(&self) -> &ModuleManifest;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> ModuleManifest {
        ModuleManifest {
            identity: ModuleIdentity {
                name: "xmip-core-transport-file".to_string(),
                version: "0.1.0".to_string(),
            },
            capabilities: vec![ModuleCapability {
                capability: "transport".to_string(),
                execution_host: ExecutionHostKind::NativeRust,
                trusted: Trusted::NotRequired,
            }],
            entrypoint: ModuleEntrypoint::Library {
                path: "libxmip_core_transport_file.so".to_string(),
                symbol: Some("xmip_create_module_v1".to_string()),
            },
            offline: Offline::Works,
            units: Vec::new(),
        }
    }

    #[test]
    fn a_manifest_round_trips_through_toml() {
        let original = manifest();
        let text = toml::to_string(&original).expect("serialize");
        let parsed: ModuleManifest = toml::from_str(&text).expect("deserialize");

        assert_eq!(original, parsed);
    }

    #[test]
    fn the_toml_keeps_its_shape() {
        let text = toml::to_string(&manifest()).expect("serialize");

        assert!(text.contains("native-rust"), "got: {text}");
        assert!(text.contains("trusted_required = false"), "got: {text}");
        assert!(text.contains("offline = true"), "got: {text}");
        assert!(
            text.contains("library_path = \"libxmip_core_transport_file.so\""),
            "got: {text}"
        );
        assert!(!text.contains("executable_path"), "got: {text}");
    }

    #[derive(Deserialize, Serialize)]
    struct Held {
        entrypoint: ModuleEntrypoint,
    }

    fn entrypoint(table: &str) -> ModuleEntrypoint {
        let held: Held = toml::from_str(&format!("[entrypoint]\n{table}")).expect("reads");
        held.entrypoint
    }

    #[test]
    fn an_entrypoint_reads_a_library_first_then_an_executable_then_nothing() {
        let both = entrypoint("library_path = \"a\"\nexecutable_path = \"b\"");
        assert_eq!(both.library(), Some("a"));

        let blank = entrypoint("library_path = \" \"\nexecutable_path = \"b\"");
        let executable = ModuleEntrypoint::Executable {
            path: "b".to_string(),
        };
        assert_eq!(blank, executable);
        assert_eq!(entrypoint(""), ModuleEntrypoint::Nothing);
    }

    #[test]
    fn a_hosts_word_is_the_word_the_manifest_writes() {
        #[derive(Serialize)]
        struct Named {
            host: ExecutionHostKind,
        }
        for host in ExecutionHostKind::ALL {
            let text = toml::to_string(&Named { host }).expect("serialize");

            assert_eq!(text.trim(), format!("host = \"{}\"", host.word()));
        }
    }

    #[test]
    fn a_module_may_claim_more_than_one_capability() {
        let mut manifest = manifest();
        manifest.capabilities.push(ModuleCapability {
            capability: "retain".to_string(),
            execution_host: ExecutionHostKind::NativeRust,
            trusted: Trusted::Required,
        });

        assert_eq!(manifest.capabilities.len(), 2);
    }
}
