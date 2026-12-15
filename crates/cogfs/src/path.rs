use crate::{CogFsError, Result};

/// Parse a virtual absolute or relative path. Traversal above virtual root is rejected.
pub(crate) fn components(path: &str) -> Result<Vec<String>> {
    if path.as_bytes().contains(&0) { return Err(CogFsError::InvalidPath); }
    let mut parts: Vec<String> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {},
            ".." => { if parts.pop().is_none() { return Err(CogFsError::InvalidPath); } },
            p if p.contains('\\') => return Err(CogFsError::InvalidPath),
            p => parts.push(p.to_owned()),
        }
    }
    Ok(parts)
}

pub(crate) fn split_parent(path: &str) -> Result<(String, String)> {
    let mut parts = components(path)?;
    let name = parts.pop().ok_or(CogFsError::InvalidPath)?;
    let parent = format!("/{}", parts.join("/"));
    Ok((parent, name))
}
