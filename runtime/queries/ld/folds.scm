; Fold ranges for ld.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (memory)
  (overlay_section)
  (phdrs)
  (section)
  (sections)
  (vers_defns)
  (vers_node)
  (version)
] @fold
