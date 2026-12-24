#!/usr/bin/env perl
# Rebuild the [icon] section of theme.toml from yazi's stock theme-dark.toml, mapping
# every icon colour to the ice palette by hue (greys by lightness).
#   perl recolor-icons.pl theme-dark.toml > icons.toml   # then replace [icon] in theme.toml
# theme-dark.toml: https://github.com/sxyazi/yazi/blob/<tag>/yazi-config/preset/theme-dark.toml
use strict;
use warnings;
use List::Util qw(max min);

# [upper hue bound, colour]; first bucket whose bound exceeds the hue wins
my @hues = (
	[15,  '#F7939B'],  # red      (ghostty 1)
	[40,  '#EF9F67'],  # orange   (added, ice-softened)
	[70,  '#D7AE52'],  # yellow   (ghostty 3)
	[165, '#8AC77D'],  # green    (ghostty 2)
	[185, '#BDE1FF'],  # cyan     (accent, ghostty 6)
	[250, '#6EBCFC'],  # blue     (added, ice-softened)
	[300, '#D19CE9'],  # purple   (ghostty 5)
	[340, '#E7BAFB'],  # pink     (ghostty 13)
	[361, '#F7939B'],  # red again
);

sub ice {
	my ($r, $g, $b) = map { hex($_) / 255 } unpack '(A2)3', shift;
	my ($max, $min) = (max($r, $g, $b), min($r, $g, $b));
	my ($l, $d) = (($max + $min) / 2, $max - $min);
	my $s = $d == 0 ? 0 : $d / (1 - abs(2 * $l - 1));
	if ($s < 0.25 || $d < 0.12) {    # greys and near-greys
		return $l > 0.75 ? '#E6F0F9' : $l > 0.45 ? '#8DA0B0' : '#7C8B99';
	}
	my $h = $max == $r ? 60 * (($g - $b) / $d)
	      : $max == $g ? 60 * (($b - $r) / $d + 2)
	      :              60 * (($r - $g) / $d + 4);
	$h += 360 if $h < 0;
	$_->[0] > $h and return $_->[1] for @hues;
}

my ($in, $dirs) = (0, 0);
while (<>) {
	$in ||= /^\[icon\]/;
	next unless $in;
	next if /^# (vim|: )/;
	$dirs = /^dirs\b/ || $dirs && !/^\]/;    # folders are all ice, like their names
	if ($dirs || /if = "dir/) { s/fg = "#[0-9a-fA-F]{6}"/fg = "#BDE1FF"/g }
	else { s/fg = "#([0-9a-fA-F]{6})"/'fg = "' . ice($1) . '"'/ge }
	print;
}
