; Fold ranges for fsharp.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (anon_record_expression)
  (arguments_spec)
  (array_pattern)
  (block_comment)
  (class_as_reference)
  (class_inherits_decl)
  (do)
  (enum_type_case)
  (enum_type_cases)
  (enum_type_defn)
  (exception_definition)
  (function_declaration_left)
  (function_expression)
  (function_or_value_defn)
  (interface_implementation)
  (interface_type_defn)
  (list_pattern)
  (method_or_prop_defn)
  (module_abbrev)
  (module_defn)
  (named_module)
  (namespace)
  (preproc_else)
  (preproc_if)
  (record_field)
  (record_fields)
  (record_pattern)
  (record_type_defn)
  (repeat_pattern)
  (trait_member_constraint)
  (type_arguments)
  (type_declaration)
  (type_definition)
  (union_type_case)
  (value_declaration)
  (value_declaration_left)
] @fold
