//! Stable, renderer-independent avatar identity.

/// Map an identity to a zero-based palette index.
///
/// FNV-1a 64-bit over UTF-8 provides a fixed result on native and WASM targets,
/// independent of Rust's changing hash implementations. An empty palette returns zero.
pub fn index(id: &str, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let hash = id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
    });
    (hash % n as u64) as usize
}

/// Return the first non-whitespace character in uppercase, or `?` when absent.
pub fn initial(name: &str) -> String {
    name.trim_start()
        .chars()
        .next()
        .map_or_else(|| "?".to_owned(), |c| c.to_uppercase().collect())
}

/// The UI avatar's visible initial, using its historical dash when the name is blank.
pub fn display_initial(name: &str) -> String {
    if name.trim().is_empty() {
        "—".into()
    } else {
        initial(name)
    }
}

/// A nonempty accessible identity; explicit whitespace is not a name.
pub fn display_label(name: &str, explicit: Option<&str>) -> String {
    explicit
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            let name = name.trim();
            (!name.is_empty()).then_some(name)
        })
        .unwrap_or("—")
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::{index, initial};

    #[test]
    fn avatar_index_is_stable_and_initial() {
        for id in ["task-01", "agent-02", "project-03", "açúcar"] {
            for n in 1..=32 {
                let first = index(id, n);
                assert!(first < n);
                assert_eq!(index(id, n), first);
            }
        }
        assert_eq!(initial("engenheiro"), "E");
        assert_eq!(initial("ávila"), "Á");
        assert_eq!(initial(""), "?");
    }

    #[test]
    fn avatar_index_is_frozen_and_initial_handles_whitespace() {
        // Exact vectors prevent colours from changing with another compiler/platform.
        assert_eq!(index("hello", 17), 10);
        assert_eq!(index("", 17), 13);
        assert_eq!(index("anything", 0), 0);
        assert_eq!(initial("  ação"), "A");
        assert_eq!(initial("  "), "?");
    }

    #[test]
    fn v2_avatar_uses_nonempty_display_identity() {
        assert_eq!(super::display_initial("  "), "—");
        assert_eq!(super::display_initial("  áurea"), "Á");
        assert_eq!(super::display_initial("李"), "李");
        assert_eq!(super::display_label(" Ana ", Some("  ")), "Ana");
        assert_eq!(super::display_label("  ", Some(" ")), "—");
        assert_eq!(
            super::display_label("Ana", Some(" Pessoa Ana ")),
            "Pessoa Ana"
        );
    }
}
