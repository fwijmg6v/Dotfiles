-- ~/.config/nvim/lua/plugins/snacks.lua

return {
    "folke/snacks.nvim",
    priority = 1000,
    lazy = false,
    keys = {
        -- VS Code style project tree in a sidebar; press again to close
        { "<leader>t", function() Snacks.explorer() end, desc = "File tree" },
    },
    opts = {
        explorer = { enabled = true },
        picker = {
            enabled = true,
            sources = {
                explorer = {
                    layout = { layout = { position = "right" } },
                    win = {
                        list = {
                            -- Graphite: y h a e = left down up right, like
                            -- everywhere else (keymaps.lua). The keys they
                            -- displace move to their Graphite spots.
                            keys = {
                                ["y"] = "explorer_close", -- left: fold dir / go to parent
                                ["h"] = "list_down",
                                ["a"] = "list_up",
                                ["e"] = "confirm", -- right: open file / unfold dir
                                ["n"] = "explorer_add", -- new file or dir/ (was a)
                                ["j"] = { "explorer_yank", mode = { "n", "x" } }, -- copy path (was y)
                                ["<c-a>"] = false, -- keep <C-a> = window up, not select all
                            },
                        },
                    },
                },
            },
        },
        notifier = { enabled = true, timeout = 3000 },
        bigfile = { enabled = true },
        quickfile = { enabled = true },
        statuscolumn = { enabled = true },
        words = { enabled = true }, -- auto-highlight references under cursor
        dashboard = {
            enabled = true,
            sections = {
                { section = "header" },
                { section = "keys", gap = 1, padding = 1 },
                { section = "recent_files", limit = 8, padding = 1 },
                { section = "startup" },
            },
        },
    },
}
