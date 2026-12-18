; Fold ranges for regex.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (anonymous_capturing_group)
  (character_class)
  (character_class_escape)
  (class_range)
  (inline_flags_group)
  (named_capturing_group)
  (named_group_backreference)
  (non_capturing_group)
  (posix_character_class)
] @fold
