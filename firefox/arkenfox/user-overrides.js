user_pref("privacy.clearHistory.browsingHistoryAndDownloads", true);
user_pref("privacy.clearOnShutdown_v2.browsingHistoryAndDownloads", true);
user_pref("toolkit.legacyUserProfileCustomizations.stylesheets", true);
user_pref("devtools.chrome.enabled", true);
user_pref("devtools.debugger.remote-enabled", true);
// alpha channel for the main window, so userChrome.css's glass is see-through
// (else Firefox only uses one with a GTK titlebar); read at startup
user_pref("mozilla.widget.use-argb-visuals", true);
// startup, new windows and new tabs open Firefox Home (ink via userContent.css,
// its content switched off in Settings > Home) instead of arkenfox's unstyled
// blank page (0102-0104)
user_pref("browser.startup.page", 1);
user_pref("browser.startup.homepage", "about:home");
user_pref("browser.newtabpage.enabled", true);
