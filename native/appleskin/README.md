# AppleSkin (Horizon Wasm mod)

Shows the saturation that vanilla keeps hidden behind the hunger bar, and what a food item
will actually restore.

- **Saturation on the hunger bar.** Each point of saturation covers half of one hunger icon,
  drawn in gold along the top edge of the bar, right to left, the way the hunger icons fill.
- **Food values in tooltips.** A food item lists `Hunger +N` and `Saturation +N.N`, read from
  the item's own `minecraft:food` component, so modded food works too.
- **Food in hand.** A pulsing preview on the hunger bar shows the hunger and saturation
  that eating the food in your main hand would restore.
- **Options > Mods > AppleSkin** controls the mod, saturation overlay, held-food preview,
  and tooltip lines.

It reads the game's own numbers. Nothing leaves your computer and nothing is written to the world.

## Switch development

The Switch branch uses the Wasm sources from the local AppleSkin 0.2.3 package.
Keep the Horizon SDK in the sibling directory `../sdk` of this repository and run
`cargo +1.99.1 test --locked --lib`. The mod version comes from `horizon-mod.toml`.

## Licence

MIT. See [NOTICE.md](NOTICE.md) for the original AppleSkin artwork credits.
