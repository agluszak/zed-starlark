(decorator) @annotation

(function_definition
    "async"? @context
    "def" @context
    name: (_) @name) @item

; BUILD rules and macros with a literal target name.
(module
  (expression_statement
    (call
      function: [(identifier) (attribute)] @context
      arguments: (argument_list
        (keyword_argument
          name: (identifier) @_key
          value: (string (string_content) @name))
        (#eq? @_key "name"))) @item))

; Named declarations and module extension handles.
(module
  (expression_statement
    (assignment
      left: (identifier) @name
      right: (call
        function: (identifier) @context
        (#match? @context "^(rule|macro|provider|repository_rule|aspect|module_extension|use_extension|use_repo_rule|transition|tag_class)$")))) @item)
