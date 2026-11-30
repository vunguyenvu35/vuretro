//! What kind of installer a `setup.exe` is, found by reading the start of the file (it is never
//! run for this), and how to run each kind without questions.

use std::io::Read;
use std::path::Path;

/// How much of the start of the file is read for a signature.
const HEAD: u64 = 16 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Setup Factory: the installers of some repacks run by themselves.
    SetupFactory,
    /// InstallShield (with or without an MSI inside).
    InstallShield,
    Inno,
    Nsis,
    /// A Windows Installer package (`.msi`).
    Msi,
    Unknown,
}

impl Kind {
    /// The name that is kept in a profile.
    pub fn id(self) -> &'static str {
        match self {
            Kind::SetupFactory => "setupfactory",
            Kind::InstallShield => "installshield",
            Kind::Inno => "inno",
            Kind::Nsis => "nsis",
            Kind::Msi => "msi",
            Kind::Unknown => "unknown",
        }
    }

    /// The arguments that make this kind of installer run without questions, or `None` when it
    /// has to be run in a window (the person follows it). `Some(&[])` is "run it as it is".
    pub fn silent_args(self) -> Option<&'static [&'static str]> {
        match self {
            Kind::SetupFactory => Some(&[]),
            // `/v` hands the rest to the MSI inside: no user interface
            Kind::InstallShield => Some(&["/s", "/v/qn"]),
            Kind::Inno => Some(&["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]),
            Kind::Nsis => Some(&["/S"]),
            // msiexec is the program, the package its argument (see `wine_installer`)
            Kind::Msi => Some(&["/qn"]),
            Kind::Unknown => None,
        }
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

/// The kind of installer that these bytes (the start of a file) are, for a file named `name`.
pub fn detect_bytes(head: &[u8], name: &str) -> Kind {
    let lower = name.to_ascii_lowercase();
    // an MSI is an OLE file, not a program
    if lower.ends_with(".msi") && head.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        return Kind::Msi;
    }
    if contains(head, b"Setup Factory") || contains(head, b"irsetup.exe") {
        Kind::SetupFactory
    } else if contains(head, b"Inno Setup") {
        Kind::Inno
    } else if contains(head, b"Nullsoft Install System") || contains(head, b"NullsoftInst") {
        Kind::Nsis
    } else if contains(head, b"InstallShield") || contains(head, b"ISScript") {
        Kind::InstallShield
    } else {
        Kind::Unknown
    }
}

/// The kind of installer in a file.
pub fn detect(file: &Path) -> Result<Kind, String> {
    let mut head = Vec::new();
    std::fs::File::open(file)
        .map_err(|e| format!("cannot open {}: {e}", file.display()))?
        .take(HEAD)
        .read_to_end(&mut head)
        .map_err(|e| e.to_string())?;
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(detect_bytes(&head, &name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pe_with(text: &str) -> Vec<u8> {
        let mut b = b"MZ\x90\x00".to_vec();
        b.extend(std::iter::repeat_n(0u8, 300));
        b.extend(text.as_bytes());
        b
    }

    #[test]
    fn each_kind_is_known_by_the_words_it_carries() {
        let kind = |t: &str| detect_bytes(&pe_with(t), "setup.exe");
        assert_eq!(
            kind("... %s\\irsetup.exe ... Setup Factory 9 Run-time"),
            Kind::SetupFactory
        );
        assert_eq!(
            kind("This installation was built with Inno Setup."),
            Kind::Inno
        );
        assert_eq!(kind("Nullsoft Install System v3.08"), Kind::Nsis);
        assert_eq!(kind("InstallShield Setup Launcher"), Kind::InstallShield);
        assert_eq!(kind("a program that is not an installer"), Kind::Unknown);
    }

    #[test]
    fn a_msi_is_known_by_its_header_and_its_name() {
        let mut ole = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
        ole.extend(b"InstallShield inside the package");
        assert_eq!(detect_bytes(&ole, "Game.MSI"), Kind::Msi);
        // the same bytes in a file that is not named like one: not taken for one
        assert_eq!(detect_bytes(&ole, "game.exe"), Kind::InstallShield);
    }

    #[test]
    fn only_the_kinds_that_can_be_run_without_questions_have_arguments() {
        assert_eq!(Kind::Inno.silent_args().unwrap()[0], "/VERYSILENT");
        assert_eq!(Kind::Nsis.silent_args(), Some(&["/S"][..]));
        assert_eq!(
            Kind::InstallShield.silent_args(),
            Some(&["/s", "/v/qn"][..])
        );
        assert_eq!(Kind::SetupFactory.silent_args(), Some(&[][..]));
        assert!(Kind::Unknown.silent_args().is_none());
        for k in [
            Kind::SetupFactory,
            Kind::InstallShield,
            Kind::Inno,
            Kind::Nsis,
            Kind::Msi,
            Kind::Unknown,
        ] {
            assert!(!k.id().is_empty());
        }
    }

    #[test]
    fn a_file_is_read_and_a_missing_one_is_an_error() {
        let dir = std::env::temp_dir().join(format!("vuretro-kind-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("setup.exe");
        std::fs::write(&f, pe_with("Nullsoft Install System")).unwrap();
        assert_eq!(detect(&f).unwrap(), Kind::Nsis);
        assert!(detect(&dir.join("nothing.exe")).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
