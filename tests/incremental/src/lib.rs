#[cfg(test)]
mod tests {
    use tree_sitter::{InputEdit, Node, Parser, Point};
    use tree_sitter_language::LanguageFn;

    extern "C" {
        fn tree_sitter_atto() -> *const ();
    }

    fn parser() -> Parser {
        let mut p = Parser::new();
        let lang = unsafe { LanguageFn::from_raw(tree_sitter_atto) };
        p.set_language(&lang.into()).expect("grammar ABI");
        p
    }

    fn point(s: &str, offset: usize) -> Point {
        assert!(s.is_char_boundary(offset));
        let bytes = &s.as_bytes()[..offset];
        let row = bytes.iter().filter(|&&b| b == b'\n').count();
        let column = bytes.iter().rev().take_while(|&&b| b != b'\n').count();
        Point { row, column }
    }

    // Include anonymous tokens, recovery flags, fields and byte/point ranges.
    fn equal(a: Node<'_>, b: Node<'_>) {
        assert_eq!(a.kind(), b.kind());
        assert_eq!(a.is_named(), b.is_named());
        assert_eq!(a.is_missing(), b.is_missing());
        assert_eq!(a.is_extra(), b.is_extra());
        assert_eq!(a.is_error(), b.is_error());
        assert_eq!(a.has_error(), b.has_error());
        assert_eq!(a.range(), b.range());
        assert_eq!(a.child_count(), b.child_count());
        for i in 0..a.child_count() {
            assert_eq!(a.field_name_for_child(i as u32), b.field_name_for_child(i as u32));
            equal(a.child(i).unwrap(), b.child(i).unwrap());
        }
    }

    #[test]
    fn incremental_recovery_matches_fresh_parse() {
        let mut source = "pub fnc main(): int {\n  // café λ\n  return 1 + 2 * 3;\n}\n".to_owned();
        let mut p = parser();
        let mut tree = p.parse(&source, None).unwrap();
        assert!(!tree.root_node().has_error());
        let edits = [
            ("café", "🦀 café\n  // extra", false),
            ("1 + 2 * 3", "(1 + 2) * 30", false),
            (": int", "", true),
            ("main()", "main() -> int", false),
            ("return", "return", false),
            ("* 30", "- 4", false),
            (";\n}", "\n}", true),
            ("- 4\n}", "- 4;\n}", false),
        ];
        for (old, replacement, should_error) in edits {
            let start = source.find(old).expect("edit target");
            let end = start + old.len();
            let mut next = source.clone();
            next.replace_range(start..end, replacement);
            let new_end = start + replacement.len();
            tree.edit(&InputEdit {
                start_byte: start,
                old_end_byte: end,
                new_end_byte: new_end,
                start_position: point(&source, start),
                old_end_position: point(&source, end),
                new_end_position: point(&next, new_end),
            });
            let incremental = p.parse(&next, Some(&tree)).unwrap();
            let fresh = parser().parse(&next, None).unwrap();
            assert_eq!(fresh.root_node().has_error(), should_error, "{next}");
            equal(incremental.root_node(), fresh.root_node());
            tree = incremental;
            source = next;
        }
    }
}
