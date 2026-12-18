; Fold ranges for gpr.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (associative_array_index)
  (attribute_declaration)
  (case_construction)
  (discrete_choice_list)
  (package_declaration)
  (project_declaration)
  (typed_string_declaration)
  (variable_declaration)
  (with_declaration)
] @fold
