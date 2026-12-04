//! A palette's search: which items a query finds, in order, up to a limit. The comparison comes
//! from the app (D8): the core carries no table of accents or cases.

/// What a query found: the items' indices to show, in their order, and how many more it found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hits {
    /// Indices into the items, at most the limit.
    pub shown: Vec<usize>,
    /// Found past the limit ("e mais N tarefas").
    pub more: usize,
}

/// The items `matches` finds for `query` (trimmed), in their order, the first `limit` shown. An
/// empty query finds everything.
pub fn filter<T>(
    items: &[T],
    query: &str,
    limit: usize,
    matches: impl Fn(&T, &str) -> bool,
) -> Hits {
    let query = query.trim();
    let mut shown: Vec<usize> = (0..items.len())
        .filter(|&i| query.is_empty() || matches(&items[i], query))
        .collect();
    let more = shown.len().saturating_sub(limit);
    shown.truncate(limit);
    Hits { shown, more }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_keeps_order_limit_and_empty_query() {
        let items = [
            "Revisão do contrato",
            "Conferir cópias",
            "Planejar a revisão",
            "revisar textos",
        ];
        let has = |t: &&str, q: &str| t.to_lowercase().contains(&q.to_lowercase());
        let h = filter(&items, "revis", 8, has);
        assert_eq!((h.shown, h.more), (vec![0, 2, 3], 0), "in the items' order");
        let h = filter(&items, "revis", 2, has);
        assert_eq!(
            (h.shown, h.more),
            (vec![0, 2], 1),
            "cut at the limit, the rest counted"
        );
        let h = filter(&items, "  ", 3, has);
        assert_eq!(
            (h.shown, h.more),
            (vec![0, 1, 2], 1),
            "empty query: all up to the limit"
        );
        let h = filter(&items, "qwz", 8, has);
        assert!(h.shown.is_empty() && h.more == 0);
    }
}
