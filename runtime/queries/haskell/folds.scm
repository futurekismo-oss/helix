; Fold ranges for haskell.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (binding_list)
  (case)
  (class)
  (class_declarations)
  (data_type)
  (declarations)
  (do)
  (do_module)
  (function)
  (function_head_parens)
  (group)
  (import_list)
  (instance_declarations)
  (lambda)
  (lambda_case)
  (left_section)
  (linear_function)
  (list)
  (list_comprehension)
  (module)
  (module_export)
  (multi_way_if)
  (newtype)
  (record)
  (right_section)
  (tuple)
  (type_params)
  (unboxed_tuple)
] @fold
