+++
key = "leader-key"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10
+++
# The leader key

## Concept

Most single keys already do something, so your own mappings need room. The **leader** is a prefix key you choose: your mappings start with it, and then one more key.

`vim.g` is a table of settings for Neovim and its plugins, and `vim.g.mapleader` holds the leader. In a mapping's keys, `<leader>` stands for it:

```lua
vim.g.mapleader = ","
vim.keymap.set("n", "<leader>q", "<cmd>quit<cr>")
```

Now `,` then `q` quits.

The order matters. `<leader>` is swapped for the leader **when the mapping is made**, so set `vim.g.mapleader` first, above every mapping that uses it. A mapping made before it gets the standard leader, `\`.

The leader is the key itself, in quotes, as text. The Space key, for example, is one space between quotes.

## Example

With the config above, plus this line below it:

```lua
vim.keymap.set("n", "<leader>h", "<cmd>help<cr>")
```

pressing `,` then `h` in Normal mode opens the help.

## Try it

In `config/nvim/init.lua`:

- make Space the leader, on the first empty line;
- below it, map `<leader>n` in Normal mode to `<cmd>set relativenumber!<cr>`, which switches relative numbers on and off.

Press `i` on each empty line, type the code, then `Esc`. Save and quit with `:wq`, then press **Reopen**.

Try it out: press Space then `n`, and the numbers down the side of the window appear; press them again and they go. Then press **Check**. Press **Reset** to start again.

## Hint

If Space then `n` does nothing, look at the order of your two lines: the leader must be set before the mapping that uses it.

## Check

`vim.g.mapleader` must be a single space, and pressing Space then `n` in Normal mode must switch `relativenumber`. A mapping made before the leader was set, and the text `"<Space>"` as the leader, each get their own message.
