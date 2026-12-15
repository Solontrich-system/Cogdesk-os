//! Virtual path helpers.

pub const HOME: &str = "/home/user";

/// Resolves `path` against `cwd`, expanding `~` and `~/`.
pub fn resolve(cwd: &str, path: &str) -> String {
    if path == "~" {
        HOME.into()
    } else if let Some(rest) = path.strip_prefix("~/") {
        normalize(&format!("{HOME}/{rest}"))
    } else if path.starts_with('/') {
        normalize(path)
    } else {
        normalize(&format!("{cwd}/{path}"))
    }
}

fn normalize(path: &str) -> String {
    let mut stack: Vec<&str> = Vec::new();
    for part in path.split('/') { match part { "" | "." => {}, ".." => { stack.pop(); }, x => stack.push(x) } }
    format!("/{}", stack.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relative_parent_and_home_paths() {
        assert_eq!(resolve("/home/user", "Documents"), "/home/user/Documents");
        assert_eq!(resolve("/home/user", ".."), "/home");
        assert_eq!(resolve("/apps", "~/Pictures"), "/home/user/Pictures");
        assert_eq!(resolve("/", "../.."), "/");
    }
}
