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
	-- one shell so the steps run in order (separate exec_cmds run in parallel)
	hl.exec_cmd("sh -c 'nm-online -q -t 30; mullvad disconnect; sleep 1; mullvad connect'")
end)
