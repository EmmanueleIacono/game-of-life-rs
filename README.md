# Conway's Game of Life (in Rust)

This is an implementation of [Conway's Game of Life](https://en.wikipedia.org/wiki/Conway%27s_Game_of_Life), written in Rust.

The project was inspired by [Ian Carey's video](https://youtu.be/kfcjJeNo_EA).

---

## The Game

**Conway's Game of Life** is a famous mathematical "game" created by mathematician John Conway in 1970.

It is a **zero-player game**: its evolution is entirely determined by its initial state. Despite its incredibly simple rules, it can generate very complex, life-like patterns. For this reason, the Game of Life is a premier example of **emergence**: how complex behaviors arise from simple, deterministic rules.

## How it Works

The game takes place on a (potentially infinite) grid of **cells**. Each cell can be in one of two states: **alive** (usually filled/black) or **dead** (empty/white).

Every cell interacts with its eight immediate neighbors (*horizontal*, *vertical*, and *diagonal*). With each tick of the clock (called a *generation*), the entire board updates at once based on **four basic rules**.

## The 4 Base Rules

| Rule | Condition |
| --- | --- |
| **1. Underpopulation** | A live cell with **fewer than 2** live neighbors dies. |
| **2. Survival** | A live cell with **2 or 3** live neighbors lives on to the next generation. |
| **3. Overpopulation** | A live cell with **more than 3** live neighbors dies. |
| **4. Reproduction** | A dead cell with **exactly 3** live neighbors becomes a live cell. |

---

## CLI Options

The grid size, seed count, and simulation speed can be configured via command-line flags:

| Flag | Short | Default | Description |
|---|---|---|---|
| `--width` | `-w` | `60` | Grid width, in cells |
| `--height` | | `60` | Grid height, in cells |
| `--seeds` | `-s` | `35` | Number of random seed clusters to place at startup |
| `--delay-ms` | `-d` | `100` | Delay between generations, in milliseconds |

**Example:**

```sh
cargo run -- --width 80 --height 40 --seeds 50 --delay-ms 50
```

Run `cargo run -- --help` for the full list of options.
