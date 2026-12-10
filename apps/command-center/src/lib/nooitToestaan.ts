/** B467: zelfde regel als `desktop_apps::nooit_bedienen` (de kern weigert ze ook): terminals, ARNET zelf, register-editor. */
const NOOIT_TOESTAAN = /command prompt|opdrachtprompt|powershell|terminal|git bash|console|regedit|registry editor|register-?editor|\b(?:cmd|wsl|bash|zsh|xterm|konsole|iterm2?|alacritty|kitty|wezterm|ubuntu|debian|arnet)\b/i;
export const magToestaan = (naam: string) => !NOOIT_TOESTAAN.test(naam);
