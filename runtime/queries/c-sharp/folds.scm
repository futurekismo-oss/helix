; Fold ranges for c-sharp.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (accessor_list)
  (block)
  (class_declaration)
  (constructor_declaration)
  (declaration_list)
  (delegate_declaration)
  (destructor_declaration)
  (enum_declaration)
  (enum_member_declaration_list)
  (initializer_expression)
  (interface_declaration)
  (method_declaration)
  (property_declaration)
  (record_declaration)
  (struct_declaration)
  (switch_body)
  (switch_section)
] @fold
