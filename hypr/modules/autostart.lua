-------------------
---- AUTOSTART ----
-------------------

-- See https://wiki.hypr.land/Configuring/Basics/Autostart/

hl.on("hyprland.start", function()
	hl.exec_cmd(Programs.terminal)
	hl.exec_cmd("awww-daemon")
	hl.exec_cmd('awww img ~/Pictures/Wallpapers/"Radial Blue.png"') -- quoted: the name has a space
	-- Amane shell (amane/, stowed to ~/.config/amane): bar + workspace dock on every
	-- monitor, power/Go menus, control center. `amane run` starts the build that
	-- `amane compile` saved; full path since ~/.cargo/bin may not be on Hyprland's PATH.
	hl.exec_cmd("~/.cargo/bin/amane run")
	-- eww, kept until the Amane shell is signed off (amane/PLAN.md, M10):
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
