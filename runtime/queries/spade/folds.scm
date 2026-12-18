; Fold ranges for spade.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (argument_list)
  (array_literal)
  (block)
  (enum_definition)
  (enum_member)
  (generic_parameters)
  (impl)
  (let_binding)
  (match_expression)
  (mod)
  (named_unpack)
  (paren_expression)
  (positional_unpack)
  (struct_definition)
  (tuple_literal)
  (tuple_pattern)
  (turbofish)
  (unit_definition)
] @fold
