# Prepare a local diff only. Publishing remains a separate maintainer action.
def main [registry: path] {
    python3 tools/prepare-registry $registry
}
