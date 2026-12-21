hl.on("hyprland.start", function()
	hl.exec_cmd(Programs.terminal)
	hl.exec_cmd("awww-daemon")
	hl.exec_cmd('awww img ~/.config/hypr/assets/Wallpapers/"Radial Blue.png"')
	-- Amane shell (amane/): runs the build `amane compile` saved. Full path, since
	-- ~/.cargo/bin may not be on Hyprland's PATH. Stuck? `pkill -x amane-shell`.
	hl.exec_cmd("~/.cargo/bin/amane run")
	hl.exec_cmd("kanata --cfg ~/.config/hypr/assets/Graphite.kbd")
	-- KDE Connect: Hyprland skips the package's /etc/xdg/autostart entry. Phones on
	-- the LAN need Mullvad's local sharing: mullvad lan set allow
	hl.exec_cmd("kdeconnectd")
	-- notifications; started here rather than by systemd, whose mako.service waits
	-- for graphical-session.target, which plain Hyprland never reaches
	hl.exec_cmd("mako")
	-- ssh agent on SSH_AUTH_SOCK (env.lua). ssh-add -l exits 2 only when no agent
	-- answers: keep one that's still running (Hyprland restart), else clear a dead
	-- agent's socket and start a fresh one
	hl.exec_cmd(
		[[sh -c 'ssh-add -l >/dev/null 2>&1; [ $? -eq 2 ] || exit 0; rm -f "$SSH_AUTH_SOCK"; exec ssh-agent -a "$SSH_AUTH_SOCK"']]
	)
	-- one shell so the steps run in order (separate exec_cmds run in parallel)
	hl.exec_cmd("sh -c 'nm-online -q -t 30; mullvad disconnect; sleep 1; mullvad connect'")
end)
