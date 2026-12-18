; Fold ranges for starlark.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (argument_list)
  (block)
  (case_clause)
  (class_definition)
  (dictionary)
  (dictionary_comprehension)
  (for_statement)
  (function_definition)
  (generator_expression)
  (if_statement)
  (import_from_statement)
  (list)
  (list_comprehension)
  (list_pattern)
  (match_statement)
  (parameters)
  (parenthesized_expression)
  (set)
  (set_comprehension)
  (try_statement)
  (tuple)
  (tuple_pattern)
  (while_statement)
  (with_statement)
] @fold
