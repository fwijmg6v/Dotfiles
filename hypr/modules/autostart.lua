-------------------
---- AUTOSTART ----
-------------------

-- See https://wiki.hypr.land/Configuring/Basics/Autostart/

hl.on("hyprland.start", function()
	hl.exec_cmd(Programs.terminal)
	hl.exec_cmd("awww-daemon")
	hl.exec_cmd('awww img ~/Pictures/Wallpapers/"Radial Blue.png"') -- quoted: the name has a space
	-- No bar at login while the Amane shell is being tested: start it by hand in a
	-- terminal with `amane dev` (Ctrl+C stops it). Amane goes here (`amane run`)
	-- only once it's signed off (amane/PLAN.md). eww, off:
	-- hl.exec_cmd("~/.config/eww/scripts/launch")
	hl.exec_cmd("kanata --cfg ~/Documents/Graphite.kbd")
	-- KDE Connect (phone clipboard, files, notifications). Hyprland skips the
	-- package's /etc/xdg/autostart entry. Phones on the LAN are only reachable
	-- with Mullvad's local network sharing on: mullvad lan set allow
	hl.exec_cmd("kdeconnectd")
	-- One shell so the steps run in order (separate exec_cmds run in parallel);
	-- wait for NetworkManager to report the network up before reconnecting.
	hl.exec_cmd("sh -c 'nm-online -q -t 30; mullvad disconnect; sleep 1; mullvad connect'")
end)
