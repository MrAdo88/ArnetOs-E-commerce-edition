/** B541: zelfde regels als de kern (`aria_terminal::vraagt_eigen_klik`), voor de demo. Opdrachten die ook onder een
 *  taakgoedkeuring altijd een eigen klik vragen; geeft de reden, of null. */
export function vraagtEigenKlik(opdracht: string): string | null {
  const l = ` ${opdracht.toLowerCase().replace(/[\n\r\t;|&(){}]/g, " ")} `;
  const woord = (w: string) => l.includes(` ${w} `);
  const tokens = l.split(/\s+/);
  const WISSEN = [
    "remove-item",
    "rm",
    "del",
    "erase",
    "rd",
    "rmdir",
    "ri",
    "clear-content",
    "clear-recyclebin",
    "remove-itemproperty",
    "uninstall-package",
    "npm uninstall",
    "pip uninstall",
    "winget uninstall",
  ];
  if (
    WISSEN.some(woord) ||
    l.includes("uninstall") ||
    l.includes("--force-delete")
  )
    return "deze opdracht wist of verwijdert iets";
  if (
    [
      "format-volume",
      "format",
      "diskpart",
      "clear-disk",
      "initialize-disk",
      "bcdedit",
      "cipher",
      "vssadmin",
      "wbadmin",
      "mkfs",
      "dd",
    ].some(woord)
  )
    return "deze opdracht wijzigt een schijf of het opstarten";
  if (
    ["stop-computer", "restart-computer", "shutdown", "logoff", "reboot"].some(
      woord,
    )
  )
    return "deze opdracht zet de computer uit of start hem opnieuw";
  if (
    [
      "reg",
      "set-itemproperty",
      "new-itemproperty",
      "set-executionpolicy",
      "set-mppreference",
      "add-mppreference",
      "netsh",
      "takeown",
      "icacls",
      "net",
      "sc",
      "sc.exe",
      "schtasks",
      "register-scheduledtask",
      "set-service",
      "new-service",
      "setx",
      "set-acl",
    ].some(woord) ||
    tokens.some((t) => t.startsWith("disable-") || t.startsWith("enable-")) ||
    l.includes("hklm:") ||
    l.includes("hkcu:") ||
    l.includes("[environment]::setenvironmentvariable")
  )
    return "deze opdracht wijzigt systeeminstellingen, rechten of diensten";
  if (
    l.includes("-verb runas") ||
    woord("sudo") ||
    woord("runas") ||
    l.includes("start-process -verb")
  )
    return "deze opdracht vraagt beheerdersrechten";
  // Korte namen alleen als heel woord ("irm" niet in "confirm", "sh" niet in "https"), lange ook als deel.
  const haalt =
    ["iwr", "irm", "curl", "curl.exe", "wget"].some(woord) ||
    [
      "invoke-webrequest",
      "invoke-restmethod",
      "downloadstring",
      "downloadfile",
      "start-bitstransfer",
    ].some((w) => l.includes(w));
  const draait =
    ["iex", "sh", "bash", "pwsh", "powershell", "cmd"].some(woord) ||
    [
      "invoke-expression",
      "start-process",
      ".exe ",
      ".msi ",
      ".ps1 ",
      ".bat ",
      ".cmd ",
    ].some((w) => l.includes(w));
  if (haalt && draait)
    return "deze opdracht downloadt iets en voert het meteen uit";
  if (
    [
      "npm publish",
      "git push",
      "gh release",
      "gh pr merge",
      "twine upload",
      "cargo publish",
    ].some((w) => l.includes(w))
  )
    return "deze opdracht publiceert iets naar buiten";
  return null;
}
