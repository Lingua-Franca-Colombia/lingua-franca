# Lingua Franca — Rust + WebAssembly (Leptos + Tailwind)

Landing page oficial bilingüe (**ES / EN**) para **Lingua Franca** (*Idiomas - Web - Logística*).

## Requisitos
- Rust (`rustup target add wasm32-unknown-unknown`)
- Trunk (`cargo install trunk`)

## Desarrollo local
```bash
trunk serve
```

## Compilar para producción (Vercel)
```bash
trunk build --release
```
