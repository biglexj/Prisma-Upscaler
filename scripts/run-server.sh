#!/usr/bin/env bash
# Inicia el servidor de desarrollo en primer plano con logs informativos
export RUST_LOG=prisma_upscaler_server=debug,tower_http=debug
cargo run -p prisma-upscaler-server
