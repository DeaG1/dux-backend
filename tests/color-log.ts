const COLORS = {
  reset: "\x1b[0m",
  green: "\x1b[32m",
  red: "\x1b[31m",
  yellow: "\x1b[33m",
  cyan: "\x1b[36m",
  magenta: "\x1b[35m",
};

let passed = 0;
let failed = 0;

export const header = (title: string) => {
  console.log(
    `${COLORS.magenta}\n========== ${title.toUpperCase()} ==========${
      COLORS.reset
    }`
  );
};

export const separator = () => {
  console.log(`${COLORS.cyan}${"─".repeat(60)}${COLORS.reset}`);
};

export const success = (msg: string) => {
  passed += 1;
  console.log(`${COLORS.green}[SUCCESS] ✔ ${msg}${COLORS.reset}`);
};

export const error = (msg: string) => {
  failed += 1;
  console.log(`${COLORS.red}[ERROR] ❌ ${msg}${COLORS.reset}`);
};

process.on("beforeExit", () => {
  const total = passed + failed;
  console.log(
    `${COLORS.yellow}\n============= SUMMARY =============${COLORS.reset}`
  );
  console.log(`${COLORS.green}Passed : ${passed}/${total}${COLORS.reset}`);
  console.log(`${COLORS.red}Failed : ${failed}/${total}${COLORS.reset}`);
  console.log("\n");
});
