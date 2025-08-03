import { before, beforeEach, describe, test } from "node:test";
import assert from "node:assert";
import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { BN } from "bn.js";
import {
  Keypair,
  LAMPORTS_PER_SOL,
  PublicKey,
  SystemProgram,
} from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  getAssociatedTokenAddress,
  getAccount,
} from "@solana/spl-token";
import { DecentralPool } from "../target/types/decentral_pool";
import fs from "fs";
import {
  header as logHeader,
  separator as logSeparator,
  success as logSuccess,
} from "./color-log";

const METADATA_PROGRAM_ID = new PublicKey(
  "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
);

// Helper function to load keypair from file
const loadKeypair = (filePath: string): Keypair => {
  console.log(`Loading keypair from: ${filePath}`);
  const secretKey = JSON.parse(fs.readFileSync(filePath, "utf-8"));
  if (!Array.isArray(secretKey)) {
    throw new Error(`Invalid keypair format in ${filePath}`);
  }
  if (secretKey.length !== 64) {
    throw new Error(`Keypair in ${filePath} must have 64 elements`);
  }
  return Keypair.fromSecretKey(Uint8Array.from(secretKey));
};

// Add header at start of suite
logHeader("Business Logic Validation Tests");

// Print separator before each individual test
beforeEach((t) => {
  logSeparator();
  logHeader(t.name);
});

describe("Business Logic Validation", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const connection = provider.connection;
  const program = anchor.workspace.decentralPool as Program<DecentralPool>;

  // Use existing devnet accounts from keypair files
  const admin = loadKeypair("./tests/keypairs/keypair-admin.json");
  const liquidityProvider = loadKeypair(
    "./tests/keypairs/keypair-liquidity-provider.json"
  );
  const approver = loadKeypair("./tests/keypairs/keypair-approver.json");

  let pool: PublicKey;
  let poolVault: PublicKey;
  let usdcMint: PublicKey;
  let liquidityProviderUsdcAta: PublicKey;
  let nftMint: Keypair;
  let nftMetadata: PublicKey;
  let metadataAccount: PublicKey;
  let masterEditionAccount: PublicKey;
  let nftAta: PublicKey;

  before(async () => {
    // Skip airdrop in devnet since accounts already have SOL
    console.log("Admin Balance:", await connection.getBalance(admin.publicKey));
    console.log(
      "LP Balance:",
      await connection.getBalance(liquidityProvider.publicKey)
    );
    console.log(
      "Approver Balance:",
      await connection.getBalance(approver.publicKey)
    );

    // Use existing USDC mint from devnet (or create if doesn't exist)
    try {
      // Try to use existing USDC mint from the main test file
      // In devnet, we should reuse the same mint for consistency
      usdcMint = await createMint(connection, admin, admin.publicKey, null, 6);
    } catch (error) {
      console.log("Creating new USDC mint for business logic tests");
      usdcMint = await createMint(connection, admin, admin.publicKey, null, 6);
    }

    // Create user USDC ATA
    liquidityProviderUsdcAta = (
      await getOrCreateAssociatedTokenAccount(
        connection,
        liquidityProvider,
        usdcMint,
        liquidityProvider.publicKey
      )
    ).address;

    // Mint USDC to user
    await mintTo(
      connection,
      admin,
      usdcMint,
      liquidityProviderUsdcAta,
      admin.publicKey,
      1_000_000_000_000, // 1M USDC
      [admin]
    );

    // Derive PDAs
    pool = PublicKey.findProgramAddressSync(
      [Buffer.from("pool"), usdcMint.toBuffer()],
      program.programId
    )[0];

    poolVault = await getAssociatedTokenAddress(usdcMint, pool, true);

    // Generate NFT accounts
    nftMint = Keypair.generate();
    nftAta = await getAssociatedTokenAddress(
      nftMint.publicKey,
      liquidityProvider.publicKey
    );

    nftMetadata = PublicKey.findProgramAddressSync(
      [Buffer.from("lp_nft"), pool.toBuffer(), nftMint.publicKey.toBuffer()],
      program.programId
    )[0];

    metadataAccount = PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        METADATA_PROGRAM_ID.toBuffer(),
        nftMint.publicKey.toBuffer(),
      ],
      METADATA_PROGRAM_ID
    )[0];

    masterEditionAccount = PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        METADATA_PROGRAM_ID.toBuffer(),
        nftMint.publicKey.toBuffer(),
        Buffer.from("edition"),
      ],
      METADATA_PROGRAM_ID
    )[0];

    // Initialize pool with known parameters for testing
    await program.methods
      .initializePool(
        new BN(1800), // 18% APY (1800 basis points)
        new BN(86400), // 1 day payment frequency
        new BN(86400), // 1 day minimum investment period
        new BN(3600), // 1 hour withdrawal delay
        new BN(1000_000000), // 1000 USDC minimum
        new BN(1000000_000000) // 1M USDC maximum
      )
      .accountsStrict({
        admin: admin.publicKey,
        pool,
        usdcMint,
        poolVault,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
      })
      .signers([admin])
      .rpc();

    // Grant roles
    const adminRoleAssignment = PublicKey.findProgramAddressSync(
      [
        Buffer.from("role_assignment"),
        pool.toBuffer(),
        Buffer.from("admin"),
        admin.publicKey.toBuffer(),
      ],
      program.programId
    )[0];

    const approverRoleAssignment = PublicKey.findProgramAddressSync(
      [
        Buffer.from("role_assignment"),
        pool.toBuffer(),
        Buffer.from("approver"),
        approver.publicKey.toBuffer(),
      ],
      program.programId
    )[0];

    await program.methods
      .initializeRoles()
      .accountsStrict({
        pool,
        admin: admin.publicKey,
        adminRoleAssignment,
        systemProgram: SystemProgram.programId,
      })
      .signers([admin])
      .rpc();

    await program.methods
      .grantRole({ approver: {} }, approver.publicKey)
      .accountsStrict({
        pool,
        roleAssignment: approverRoleAssignment,
        admin: admin.publicKey,
        adminRoleAssignment,
        systemProgram: SystemProgram.programId,
      })
      .signers([admin])
      .rpc();
  });

  test("Reward Calculation Validation", async () => {
    const depositAmount = 100_000_000000; // 100k USDC

    // Make deposit
    await program.methods
      .deposit(new BN(depositAmount))
      .accountsStrict({
        pool,
        nftMint: nftMint.publicKey,
        nftMetadata,
        liquidityProviderTokenAta: nftAta,
        liquidityProviderUsdcAta,
        poolVault,
        usdcMint,
        liquidityProvider: liquidityProvider.publicKey,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
        metadata: metadataAccount,
        masterEdition: masterEditionAccount,
        metadataProgram: METADATA_PROGRAM_ID,
      })
      .signers([liquidityProvider, nftMint])
      .rpc();

    // Fetch initial state
    const poolAccount = await program.account.decentralPool.fetch(pool);
    const nftMetadataAccount = await program.account.poolTokenMetadata.fetch(
      nftMetadata
    );

    // Validate initial state
    assert.strictEqual(
      poolAccount.totalPrincipalShares.toNumber(),
      depositAmount
    );
    assert.strictEqual(
      nftMetadataAccount.principalAmount.toNumber(),
      depositAmount
    );
    assert.strictEqual(nftMetadataAccount.principalRedeemed.toNumber(), 0);

    // Wait for time to pass (simulate reward accrual)
    await new Promise((resolve) => setTimeout(resolve, 2000));

    // Call reward update
    await program.methods
      .updateRewardAccrual()
      .accountsStrict({
        pool,
      })
      .rpc();

    // Fetch updated state
    const updatedPoolAccount = await program.account.decentralPool.fetch(pool);

    // Validate rewards were calculated
    assert(
      updatedPoolAccount.cumulativeRewardPerShare.gt(
        poolAccount.cumulativeRewardPerShare
      ),
      "Cumulative reward per share should increase over time"
    );

    assert(
      updatedPoolAccount.lastUpdateTime > poolAccount.lastUpdateTime,
      "Last update time should be updated"
    );

    console.log("✔ Reward calculation validation passed");
  });

  test("Time Period Validation", async () => {
    // Try to request principal withdrawal immediately (should fail)
    const principalWithdrawalRequest = PublicKey.findProgramAddressSync(
      [
        Buffer.from("principal_withdrawal"),
        pool.toBuffer(),
        nftMint.publicKey.toBuffer(),
      ],
      program.programId
    )[0];

    try {
      await program.methods
        .requestPrincipalWithdrawal()
        .accountsStrict({
          pool,
          nftMint: nftMint.publicKey,
          nftMetadata,
          withdrawalRequest: principalWithdrawalRequest,
          liquidityProvider: liquidityProvider.publicKey,
          systemProgram: SystemProgram.programId,
          rent: anchor.web3.SYSVAR_RENT_PUBKEY,
        })
        .signers([liquidityProvider])
        .rpc();

      assert.fail(
        "Should have failed due to minimum investment period not met"
      );
    } catch (error) {
      assert(
        error.toString().includes("BelowMinimumInvestmentPeriod"),
        "Should fail with BelowMinimumInvestmentPeriod error"
      );
    }

    console.log("✔ Time period validation passed");
  });

  test("Transfer Amount Validation", async () => {
    // Check balances before and after operations
    const userBalanceBefore = await getAccount(
      connection,
      liquidityProviderUsdcAta
    );
    const vaultBalanceBefore = await getAccount(connection, poolVault);

    const depositAmount = 50_000_000000; // 50k USDC
    const newNftMint = Keypair.generate();
    const newNftAta = await getAssociatedTokenAddress(
      newNftMint.publicKey,
      liquidityProvider.publicKey
    );
    const newNftMetadata = PublicKey.findProgramAddressSync(
      [Buffer.from("lp_nft"), pool.toBuffer(), newNftMint.publicKey.toBuffer()],
      program.programId
    )[0];
    const newMetadataAccount = PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        METADATA_PROGRAM_ID.toBuffer(),
        newNftMint.publicKey.toBuffer(),
      ],
      METADATA_PROGRAM_ID
    )[0];
    const newMasterEditionAccount = PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        METADATA_PROGRAM_ID.toBuffer(),
        newNftMint.publicKey.toBuffer(),
        Buffer.from("edition"),
      ],
      METADATA_PROGRAM_ID
    )[0];

    // Make another deposit
    await program.methods
      .deposit(new BN(depositAmount))
      .accountsStrict({
        pool,
        nftMint: newNftMint.publicKey,
        nftMetadata: newNftMetadata,
        liquidityProviderTokenAta: newNftAta,
        liquidityProviderUsdcAta,
        poolVault,
        usdcMint,
        liquidityProvider: liquidityProvider.publicKey,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
        metadata: newMetadataAccount,
        masterEdition: newMasterEditionAccount,
        metadataProgram: METADATA_PROGRAM_ID,
      })
      .signers([liquidityProvider, newNftMint])
      .rpc();

    // Check balances after
    const userBalanceAfter = await getAccount(
      connection,
      liquidityProviderUsdcAta
    );
    const vaultBalanceAfter = await getAccount(connection, poolVault);

    // Validate exact amounts transferred
    const userBalanceChange =
      Number(userBalanceBefore.amount) - Number(userBalanceAfter.amount);
    const vaultBalanceChange =
      Number(vaultBalanceAfter.amount) - Number(vaultBalanceBefore.amount);

    assert.strictEqual(
      userBalanceChange,
      depositAmount,
      "User balance should decrease by exact deposit amount"
    );
    assert.strictEqual(
      vaultBalanceChange,
      depositAmount,
      "Vault balance should increase by exact deposit amount"
    );

    console.log("✔ Transfer amount validation passed");
  });

  test("PDA State Consistency", async () => {
    // Fetch all relevant accounts
    const poolAccount = await program.account.decentralPool.fetch(pool);
    const nftMetadataAccount1 = await program.account.poolTokenMetadata.fetch(
      nftMetadata
    );

    // Find the second NFT metadata
    const secondNftMint = PublicKey.findProgramAddressSync(
      [Buffer.from("lp_nft"), pool.toBuffer()],
      program.programId
    );

    // Calculate expected totals from individual positions
    const totalExpectedShares = 100_000_000000 + 50_000_000000; // From our two deposits

    // Validate pool state consistency
    assert.strictEqual(
      poolAccount.totalPrincipalShares.toNumber(),
      totalExpectedShares,
      "Pool total shares should equal sum of all positions"
    );

    // Validate individual position state
    assert.strictEqual(
      nftMetadataAccount1.pool.toBase58(),
      pool.toBase58(),
      "NFT metadata should reference correct pool"
    );

    assert.strictEqual(
      nftMetadataAccount1.owner.toBase58(),
      liquidityProvider.publicKey.toBase58(),
      "NFT metadata should reference correct owner"
    );

    // Validate pool configuration integrity
    assert.strictEqual(poolAccount.fixedApyBasisPoints.toNumber(), 1800);
    assert.strictEqual(poolAccount.paymentFrequencySeconds.toNumber(), 86400);
    assert.strictEqual(
      poolAccount.minimumInvestmentPeriodSeconds.toNumber(),
      86400
    );
    assert.strictEqual(
      poolAccount.minimumInvestmentAmount.toNumber(),
      1000_000000
    );
    assert.strictEqual(
      poolAccount.maximumInvestmentAmount.toNumber(),
      1000000_000000
    );

    // Validate pool is not paused/shutdown
    assert.strictEqual(poolAccount.isPaused, false);
    assert.strictEqual(poolAccount.isShutdown, false);

    console.log("✔ PDA state consistency validation passed");
  });

  test("Investment Limits Validation", async () => {
    // Test minimum amount validation
    try {
      const tooSmallAmount = 500_000000; // 500 USDC (below 1000 minimum)
      const testNftMint = Keypair.generate();
      const testNftAta = await getAssociatedTokenAddress(
        testNftMint.publicKey,
        liquidityProvider.publicKey
      );
      const testNftMetadata = PublicKey.findProgramAddressSync(
        [
          Buffer.from("lp_nft"),
          pool.toBuffer(),
          testNftMint.publicKey.toBuffer(),
        ],
        program.programId
      )[0];
      const testMetadataAccount = PublicKey.findProgramAddressSync(
        [
          Buffer.from("metadata"),
          METADATA_PROGRAM_ID.toBuffer(),
          testNftMint.publicKey.toBuffer(),
        ],
        METADATA_PROGRAM_ID
      )[0];
      const testMasterEditionAccount = PublicKey.findProgramAddressSync(
        [
          Buffer.from("metadata"),
          METADATA_PROGRAM_ID.toBuffer(),
          testNftMint.publicKey.toBuffer(),
          Buffer.from("edition"),
        ],
        METADATA_PROGRAM_ID
      )[0];

      await program.methods
        .deposit(new BN(tooSmallAmount))
        .accountsStrict({
          pool,
          nftMint: testNftMint.publicKey,
          nftMetadata: testNftMetadata,
          liquidityProviderTokenAta: testNftAta,
          liquidityProviderUsdcAta,
          poolVault,
          usdcMint,
          liquidityProvider: liquidityProvider.publicKey,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          rent: anchor.web3.SYSVAR_RENT_PUBKEY,
          metadata: testMetadataAccount,
          masterEdition: testMasterEditionAccount,
          metadataProgram: METADATA_PROGRAM_ID,
        })
        .signers([liquidityProvider, testNftMint])
        .rpc();

      assert.fail("Should have failed due to amount below minimum");
    } catch (error) {
      assert(
        error.toString().includes("AmountBelowMinimum"),
        "Should fail with AmountBelowMinimum error"
      );
    }

    // Test zero amount validation
    try {
      const zeroAmount = 0;
      const testNftMint2 = Keypair.generate();
      const testNftAta2 = await getAssociatedTokenAddress(
        testNftMint2.publicKey,
        liquidityProvider.publicKey
      );
      const testNftMetadata2 = PublicKey.findProgramAddressSync(
        [
          Buffer.from("lp_nft"),
          pool.toBuffer(),
          testNftMint2.publicKey.toBuffer(),
        ],
        program.programId
      )[0];
      const testMetadataAccount2 = PublicKey.findProgramAddressSync(
        [
          Buffer.from("metadata"),
          METADATA_PROGRAM_ID.toBuffer(),
          testNftMint2.publicKey.toBuffer(),
        ],
        METADATA_PROGRAM_ID
      )[0];
      const testMasterEditionAccount2 = PublicKey.findProgramAddressSync(
        [
          Buffer.from("metadata"),
          METADATA_PROGRAM_ID.toBuffer(),
          testNftMint2.publicKey.toBuffer(),
          Buffer.from("edition"),
        ],
        METADATA_PROGRAM_ID
      )[0];

      await program.methods
        .deposit(new BN(zeroAmount))
        .accountsStrict({
          pool,
          nftMint: testNftMint2.publicKey,
          nftMetadata: testNftMetadata2,
          liquidityProviderTokenAta: testNftAta2,
          liquidityProviderUsdcAta,
          poolVault,
          usdcMint,
          liquidityProvider: liquidityProvider.publicKey,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          rent: anchor.web3.SYSVAR_RENT_PUBKEY,
          metadata: testMetadataAccount2,
          masterEdition: testMasterEditionAccount2,
          metadataProgram: METADATA_PROGRAM_ID,
        })
        .signers([liquidityProvider, testNftMint2])
        .rpc();

      assert.fail("Should have failed due to invalid amount");
    } catch (error) {
      assert(
        error.toString().includes("InvalidAmount"),
        "Should fail with InvalidAmount error"
      );
    }

    console.log("✔ Investment limits validation passed");
  });
});
