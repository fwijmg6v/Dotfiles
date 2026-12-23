-- beside nvim (fish/functions/nvide.fish): only the file list
if os.getenv("NVIDE_SOCKET") then
	require("compact"):setup()
end
