# Docker Build Optimization Guide

## cargo-chef for Dependency Caching

The `Dockerfile` uses [cargo-chef](https://github.com/LukeMathWalker/cargo-chef) for optimal dependency caching in Docker builds.

### How It Works

cargo-chef splits the build into three stages:

1. **Planner** - Analyzes your project and generates a recipe file
2. **Builder** - Uses the recipe to build dependencies separately from source
3. **Runtime** - Copies the final binary to a minimal distroless image

This ensures dependencies are only rebuilt when `Cargo.toml` or `Cargo.lock` changes.

### Usage

**First build:**
```bash
docker compose build
```

**Subsequent builds:**
- **Code changes only**: ~30 seconds (dependencies cached)
- **Dependency changes**: ~5-10 minutes (rebuilds deps + code)

### Build Commands

```bash
# Regular build
docker compose build

# Force full rebuild (no cache)
docker compose build --no-cache

# Pull latest base images first
docker compose build --pull

# Direct docker build
docker build -t fat-rust .
```

## Build Performance

| Scenario | Time | Cache Hit |
|----------|------|-----------|
| First build | ~5-10 min | ❌ No cache |
| Code change only | ~30 sec | ✅ Deps cached |
| Add/update dependency | ~5-10 min | ⚠️ Partial cache |
| Change Rust version | ~5-10 min | ❌ No cache |

## Benefits

✅ **Smart caching** - Dependencies cached separately from source code
✅ **Fast iteration** - Source changes = fast rebuild (~30 seconds)
✅ **Standard Docker** - Works with docker and docker compose
✅ **No extra setup** - No special configuration or BuildKit required
✅ **Multi-stage** - Final image is minimal distroless (no build tools)
