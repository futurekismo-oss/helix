; Fold ranges for picat.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (action_rule)
  (actor_definition)
  (arguments)
  (array_expression)
  (atom)
  (braced_goal)
  (do_statement)
  (foreach_statement)
  (function_definition)
  (function_fact)
  (function_rule)
  (if_statement)
  (list_expression)
  (nonbacktrackable_predicate_rule)
  (parameters)
  (predicate_definition)
  (predicate_fact)
  (predicate_rule)
  (while_statement)
] @fold
