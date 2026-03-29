default: dev

dev:
    cd visualizer && bun run build
    dx serve -p polymatheia

dev-parallel:
    cd visualizer && bun run build --watch &
    dx serve -p polymatheia

build:
    cd visualizer && bun install && bun run build
    dx build --release -p polymatheia

viz-build:
    cd visualizer && bun run build

viz-watch:
    cd visualizer && bun run build --watch

check:
    cargo check --workspace
