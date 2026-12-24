-- load it now: compact.yazi's `l l` runs in sync context, where yazi can't load a plugin
require("tree")
require("branch"):setup()

-- beside nvim (fish/functions/nvide.fish): only the file list
if os.getenv("NVIDE_SOCKET") then
	require("compact"):setup()
end
