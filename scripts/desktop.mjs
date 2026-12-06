#!/usr/bin/env node
// Lance la CLI Tauri (ou cargo check) en s'assurant que ~/.cargo/bin est dans
// le PATH, y compris quand le shell de l'utilisateur ne l'a pas encore chargé.

import { spawn } from "node:child_process";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";

const root = process.cwd();
const pathKey =
  Object.keys(process.env).find((key) => key.toUpperCase() === "PATH") ?? "PATH";
const env = {
  ...process.env,
  [pathKey]: [join(homedir(), ".cargo", "bin"), process.env[pathKey]]
    .filter(Boolean)
    .join(delimiter),
};

const [command, ...args] = process.argv.slice(2);
const isCheck = command === "check";
const executable = isCheck ? "cargo" : process.execPath;
const commandArgs = isCheck
  ? ["check", "--manifest-path", "src-tauri/Cargo.toml"]
  : [
      join(root, "node_modules", "@tauri-apps", "cli", "tauri.js"),
      command ?? "build",
      ...args,
    ];

const child = spawn(executable, commandArgs, {
  cwd: root,
  env,
  stdio: "inherit",
});

child.on("exit", (code, signal) => {
  if (signal) {
    process.kill(process.pid, signal);
    return;
  }
  process.exit(code ?? 1);
});
