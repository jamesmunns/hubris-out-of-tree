# Hubris Out Of Tree Demo

A Hubris image for the STM32H753 Nucleo board (NUCLEO-H753ZI), built outside the
Hubris repository. It blinks the board's three LEDs in turn.

This is based on the (currently not merged)
[hubris#2809](https://github.com/oxidecomputer/hubris/pull/2809) PR.

## Building

```console
$ cargo xtask dist app/nucleo-blinky/app.toml
```

This writes the archive to `target/nucleo-blinky/dist/default/`.

## Flashing

```console
cargo xtask flash app/nucleo-blinky/app.toml
```

## Humility-ing

```console
cargo xtask humility app/nucleo-blinky/app.toml -- tasks
```
