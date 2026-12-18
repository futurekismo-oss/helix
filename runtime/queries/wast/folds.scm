; Fold ranges for wast.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (assert_trap_module)
  (block_block)
  (block_if)
  (block_loop)
  (comment_block)
  (comment_block_annot)
  (elem_list)
  (export_desc_table)
  (expr1_block)
  (expr1_if)
  (expr1_loop)
  (func_type_params)
  (func_type_params_many)
  (func_type_params_one)
  (if_block)
  (instr_block)
  (instr_list)
  (module)
  (module_field)
  (module_field_data)
  (module_field_elem)
  (module_field_export)
  (module_field_func)
  (module_field_global)
  (module_field_import)
  (module_field_memory)
  (module_field_start)
  (module_field_table)
  (op_table_copy)
  (op_table_init)
  (script_module)
  (script_module_binary)
  (script_module_quote)
  (table_fields_elem)
  (table_use)
] @fold
