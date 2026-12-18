; Fold ranges for inko.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (array)
  (assign_field)
  (assign_local)
  (assign_receiver_field)
  (binary)
  (block)
  (bounds)
  (cast)
  (class)
  (class_pattern)
  (closure)
  (compound_assign_field)
  (compound_assign_local)
  (compound_assign_receiver_field)
  (define_constant)
  (define_variable)
  (external_function)
  (grouped_expression)
  (implement_trait)
  (match)
  (method)
  (or_pattern)
  (reopen_class)
  (replace_field)
  (replace_local)
  (symbols)
  (trait)
  (tuple)
  (tuple_pattern)
  (type_arguments)
] @fold
