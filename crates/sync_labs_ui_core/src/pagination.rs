//! Bounded one-based page windows.
/// An actual numbered page or an unselectable interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageToken {
    /// Page in 1..=total.
    Number(usize),
    /// Skipped page numbers.
    Gap,
}

/// Current page and at most seven tokens. Empty lists have no current page.
pub fn page_window(page: usize, total: usize) -> (Option<usize>, Vec<PageToken>) {
    if total == 0 {
        return (None, Vec::new());
    }
    let page = page.clamp(1, total);
    let mut pages = vec![
        1,
        page.saturating_sub(1).max(1),
        page,
        page.saturating_add(1).min(total),
        total,
    ];
    if total <= 7 {
        pages = (1..=total).collect();
    }
    pages.sort_unstable();
    pages.dedup();
    let mut tokens = Vec::new();
    let mut previous = 0;
    for n in pages {
        if previous != 0 && n - previous > 1 {
            tokens.push(PageToken::Gap);
        }
        tokens.push(PageToken::Number(n));
        previous = n;
    }
    (Some(page), tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_and_extreme_page_windows() {
        assert_eq!(page_window(1, 0), (None, vec![]));
        assert_eq!(page_window(0, 1), (Some(1), vec![PageToken::Number(1)]));
        assert_eq!(
            page_window(6, 12),
            (
                Some(6),
                vec![
                    PageToken::Number(1),
                    PageToken::Gap,
                    PageToken::Number(5),
                    PageToken::Number(6),
                    PageToken::Number(7),
                    PageToken::Gap,
                    PageToken::Number(12)
                ]
            )
        );
        let (selected, tokens) = page_window(usize::MAX, usize::MAX);
        assert_eq!(selected, Some(usize::MAX));
        assert!(tokens.len() <= 7);
        assert_eq!(tokens.last(), Some(&PageToken::Number(usize::MAX)));
    }
}
