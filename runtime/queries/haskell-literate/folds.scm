; Fold ranges for haskell-literate.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (latex_begin)
  (latex_code_block)
  (markdown_code_block)
] @fold
