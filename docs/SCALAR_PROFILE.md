# Bounded scalar tooling grammar v0

This first parser is intentionally incomplete. It is based on actual Atto-authored scalar seed spelling in atto-source.atto/src/scalar_codegen.atto and the accepted mandatory named-return annotation target in atto-spec/language/explicit-callable-return-types-v1.md (blob 96ec7a0e7753d64e3a5add27c59ddfce6865c0b6). It is not a complete grammar and may accept semantically invalid code.

Supported pilot: name-first fnc with optional pub, mandatory colon/arrow result annotations, simple ASCII type/name tokens, typed parameters, braces, scalar decimal expressions, calls, return, seed val declarations, if/then/else/fi, and line comments. No actor/class, ownership, generic, string, symbol, import, Unicode identifier, or return-first support is claimed. Operator precedence in this pilot must be checked against normative spec and real compiler trees before broader use.

Local verification: install tree-sitter-cli@0.25.10, run tree-sitter generate and tree-sitter test; the workflow also tests missing return annotation recovery. Generated parser and query validation, incremental edit versus full parse, negative corpus, real compiler syntax comparison and package bindings are remaining tasks. No recovered tree or successful generation certifies compiler admission or guest execution. No publishing or editor adoption until verification.

Related: atto-spec #522, atto-format #119, atto-tooling-conformance #19, atto-vscode #17, atto-sublime #20.
