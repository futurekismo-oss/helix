; Fold ranges for blueprint.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (array)
  (block)
  (function)
  (import_statement)
  (layout_definition)
  (menu_definition)
  (menu_section)
  (object_definition)
  (property_definition)
  (styles_list)
  (template_definition)
] @fold
