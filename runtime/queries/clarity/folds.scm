; Fold ranges for clarity.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (ascii_string_type)
  (basic_native_form)
  (buffer_type)
  (constant_definition)
  (contract_function_call)
  (function_parameter)
  (function_signature)
  (function_signature_for_trait)
  (fungible_token_definition)
  (let_expression)
  (list_lit)
  (list_type)
  (local_binding)
  (mapping_definition)
  (non_fungible_token_definition)
  (optional_type)
  (private_function)
  (public_function)
  (read_only_function)
  (response_lit)
  (response_type)
  (some_lit)
  (trait_definition)
  (trait_implementation)
  (trait_usage)
  (tuple_lit)
  (tuple_type)
  (tuple_type_for_trait)
  (utf8_string_type)
  (variable_definition)
] @fold
