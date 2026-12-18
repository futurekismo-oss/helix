; Fold ranges for caddyfile.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block)
  (global_options)
  (matcher_block)
  (named_route)
  (site_block)
  (snippet_definition)
] @fold
