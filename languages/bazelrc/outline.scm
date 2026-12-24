(command
  name: (command_name) @context
  ":" @context
  config: (config_name) @name) @item

[(import "import" @context (import_path) @name)
 (try_import "try-import" @context (import_path) @name)] @item
