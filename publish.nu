let version = open Cargo.toml | get package.version;
if ("extensions" | path exists) { error make {msg: "The extensions directory already exists"} }
gh repo clone zed-industries/extensions;
let repository = open extension.toml | get repository
let registered = git -C extensions config -f .gitmodules --get submodule.extensions/bazel.url | complete
if $registered.exit_code != 0 or (($registered.stdout | str trim | str replace --regex '\.git$' '') != $repository) {
    error make {msg: "The Bazel registry entry must point to this fork before publishing"}
}
open extensions/extensions.toml --raw
    | str replace --multiline '(submodule\s*=\s*"extensions/bazel"\s+version\s*=\s*)(".*")' $'${1}"($version)"'
    | save extensions/extensions.toml --force;
cd extensions;
git submodule update --init extensions/bazel;
git checkout
cd extensions/bazel;
git checkout $version;
cd ...;
git add -A;
git checkout -b $"chore/update-bazel-($version)";
# zed maintainers prefer this title
git commit -m $"Update Bazel to v($version)";
gh repo set-default zed-industries/extensions;
gh pr create --fill;
gh pr view --web;
cd ..;
