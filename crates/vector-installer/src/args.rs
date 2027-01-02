//! The command line the in-app updaters speak: `/P` silent, `/R` start the app after, `/D=<dir>`
//! the folder (what NSIS took; it ends the line, so it may hold spaces).

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Args {
    pub silent: bool,
    pub relaunch: bool,
    pub dir: Option<String>,
    /// Apps & Features' Modify: open on what is installed.
    pub modify: bool,
    /// The uninstaller's temporary copy, and the folder it was started from.
    pub from: Option<String>,
}

pub fn parse<S: AsRef<str>>(argv: &[S]) -> Args {
    let mut out = Args::default();
    let mut i = 0;
    while i < argv.len() {
        let a = argv[i].as_ref();
        if a.eq_ignore_ascii_case("/P") || a.eq_ignore_ascii_case("/S") {
            out.silent = true;
        } else if a.eq_ignore_ascii_case("/R") {
            out.relaunch = true;
        } else if a.eq_ignore_ascii_case("/modify") {
            out.modify = true;
        } else if let Some(dir) = a.strip_prefix("--from=") {
            out.from = Some(dir.trim_matches('"').to_string());
        } else if a.len() >= 3 && a[..3].eq_ignore_ascii_case("/D=") {
            // The rest of the line belongs to the path.
            let mut dir = a[3..].to_string();
            for rest in &argv[i + 1..] {
                dir.push(' ');
                dir.push_str(rest.as_ref());
            }
            out.dir = Some(dir.trim_matches('"').to_string());
            break;
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_updaters_line_parses() {
        let a = parse(&["/P", "/R", r"/D=C:\Users\a b\AppData\Local\Vector"]);
        assert!(a.silent && a.relaunch);
        assert_eq!(a.dir.as_deref(), Some(r"C:\Users\a b\AppData\Local\Vector"));
    }

    #[test]
    fn a_dir_with_spaces_split_by_the_shell_is_joined() {
        let a = parse(&["/D=C:\\Program", "Files\\Vector"]);
        assert_eq!(a.dir.as_deref(), Some(r"C:\Program Files\Vector"));
    }

    #[test]
    fn the_uninstallers_own_flags_parse() {
        let a = parse(&["/modify", r"--from=C:\V x"]);
        assert!(a.modify && !a.silent);
        assert_eq!(a.from.as_deref(), Some(r"C:\V x"));
    }

    #[test]
    fn no_arguments_is_an_interactive_run() {
        assert_eq!(parse::<&str>(&[]), Args::default());
    }
}
