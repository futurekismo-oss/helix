; Fold ranges for git-attributes.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (attribute_set)
  (attribute_set_to)
  (bracket_char_class)
] @fold
