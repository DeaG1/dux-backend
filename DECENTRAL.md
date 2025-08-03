Abstract:
This document specifies the Decentral Protocol, a decentralized finance (DeFi) system designed for managing investment pools that offer fixed returns to liquidity providers (LPs). LPs deposit stablecoins and receive Non-Fungible Tokens (NFTs) representing their share in the pool. The protocol facilitates yield accrual based on a pre-defined Annual Percentage Yield (APY) and manages the lifecycle of investments, including deposits, yield claims, and principal withdrawals. The system is built with UUPS upgradeable smart contracts and utilizes a robust role-based access control mechanism. This specification details the protocol's architecture, core components, operational flows, and the underlying financial calculations, intended to serve as a guide for understanding and potentially replicating the protocol on other blockchain platforms.

1. Introduction
   1.1. Protocol Goal
   The primary goal of the Decentral Protocol is to provide a transparent and automated platform for investors to earn fixed-yield returns on their stablecoin deposits. The pooled funds can then be utilized by a designated entity (e.g., the "borrower" or protocol administrator) for off-chain investments or other purposes, with the protocol ensuring that LPs receive their contractually agreed-upon returns.

1.2. System Architecture
The protocol comprises three main smart contracts, along with a utility library:

1.  PoolToken.sol: An ERC721Enumerable contract that issues NFTs representing an investor's liquidity position (LP) in a specific DecentralPool. Each token stores metadata critical for reward calculation and principal tracking.

2.  DecentralPool.sol: The core contract managing a single investment pool for a specific stablecoin. It handles deposits, withdrawals, yield accrual, and interaction with the PoolToken contract. Each pool operates with its own fixed APY and other parameters.

3.  DecentralFactory.sol: A factory contract responsible for deploying new DecentralPool instances (as UUPS proxies). This allows for the creation of multiple isolated pools with potentially different configurations or stablecoins.

4.  Accountant.sol: A library contract providing standardized functions for financial calculations, primarily yield accrual, using fixed-point arithmetic.

All primary contracts (PoolToken, DecentralPool, DecentralFactory) are designed using the UUPS (Universal Upgradeable Proxy Standard) pattern for upgradability.

1.3. Core Concepts
•Fixed APY Investment Pools: Each DecentralPool offers a fixed Annual Percentage Yield (APY) on deposited stablecoins.

•LP NFTs (PoolToken): Investor positions are tokenized as NFTs. This allows for transferability of positions and individual tracking of principal and rewards.

•Reward Distribution per Share: The protocol uses a "reward per share" mechanism to fairly distribute accrued yield among LPs. Each LP token tracks its rewardDebt to ensure it only receives yield accrued during its participation.

•Managed Withdrawals: Yield and principal withdrawals involve a request-approve-execute flow, often with time-based conditions (e.g., payment frequency, minimum investment period, withdrawal delay).

•Role-Based Access Control: Operations are governed by OpenZeppelin's AccessControl, defining specific roles for administrative tasks, approvals, and liquidity management.

2. Contract Specifications
   2.1. PoolToken (ERC721 LP Token)
   2.1.1. Overview
   PoolToken.sol is an ERC721Enumerable, UUPS upgradeable contract. It mints unique NFTs to investors upon their deposit into a DecentralPool. Each NFT represents the investor's share and associated data.

2.1.2. State Variables
The most critical state is stored in the tokenInfo mapping:
mapping(uint256 => TokenInfo) public tokenInfo;

The TokenInfo struct is defined as:

// src/PoolToken.sol
28: struct TokenInfo {
29: address pool; // The DecentralPool this token belongs to
30: uint256 principalAmount; // Initial principal deposited (in stablecoin base units)
31: uint256 principalRedeemed; // Principal already withdrawn
32: uint256 rewardDebt; // Accumulated rewards already accounted for (scaled by Accountant.REWARD_PRECISION)
33: uint256 createdAt; // Timestamp of minting
34: uint256 lastYieldPayoutTime; // Timestamp of last yield withdrawal for frequency check
35: }
•\_nextTokenId: A counter for generating unique token IDs.

•\_baseTokenURI: Base URI for token metadata.

2.1.3. Key Functions and Logic
•initialize(string memory \_name, string memory \_symbol, string memory initialBaseURI, address \_initialAdmin): Initializes the contract name, symbol, base URI, and sets up admin roles.

•mint(address \_to, uint256 \_principalAmount, address \_pool, uint256 \_initialRewardDebt):

•Callable only by an address with POOL_ROLE (typically a DecentralPool contract).

•Requires msg.sender == \_pool.

•Mints a new NFT to \_to, associating it with \_pool.

•Stores \_principalAmount and \_initialRewardDebt (calculated by the calling pool) in TokenInfo.

•Sets createdAt and lastYieldPayoutTime to block.timestamp.

// src/PoolToken.sol
145: tokenInfo[tokenId] = TokenInfo({
146: pool: \_pool,
147: principalAmount: \_principalAmount,
148: principalRedeemed: 0,
149: rewardDebt: \_initialRewardDebt, // Set initial debt
150: createdAt: block.timestamp,
151: lastYieldPayoutTime: block.timestamp // Start payout timer from mint
152: });
155: \_safeMint(\_to, tokenId);
•burn(uint256 \_tokenId):

•Callable only by an address with BURNER_ROLE.

•Requires tokenInfo[_tokenId].principalRedeemed == tokenInfo[_tokenId].principalAmount.

•Burns the NFT and deletes its TokenInfo.

•recordPrincipalRedemption(uint256 \_tokenId, uint256 \_principalRedeemedDelta):

•Callable by the token's associated pool (POOL_ROLE).

•Increments tokenInfo[_tokenId].principalRedeemed.

•updateRewardDebt(uint256 \_tokenId, uint256 \_newRewardDebt):

•Callable by the token's associated pool (POOL_ROLE).

•Updates tokenInfo[_tokenId].rewardDebt.

•updateLastYieldPayoutTime(uint256 \_tokenId, uint256 \_newTimestamp):

•Callable by the token's associated pool (POOL_ROLE).

•Updates tokenInfo[_tokenId].lastYieldPayoutTime.

•setBaseURI(string memory baseURI\_): Sets the base URI for token metadata, callable by ADMIN_ROLE.

•registerPool(address \_poolAddress):

•Callable by ADMIN_ROLE.

•Grants POOL_ROLE and BURNER_ROLE to the specified \_poolAddress. This allows the pool to interact with PoolToken for minting, burning, and updating token states.

•getTokenInfo(uint256 \_tokenId): View function to retrieve the TokenInfo for a token.

2.1.4. Roles
Defined using keccak256("ROLE_NAME"):

•ADMIN_ROLE: Manages contract settings like base URI and can grant/revoke other roles, including registering pools.

•POOL_ROLE: Granted to DecentralPool contracts. Allows them to call mint, updateRewardDebt, recordPrincipalRedemption, updateLastYieldPayoutTime.

•BURNER_ROLE: Granted to DecentralPool contracts and potentially admins. Allows them to call burn.

•UPGRADER_ROLE: Can authorize contract upgrades.

2.2. DecentralPool (Investment Pool)
2.2.1. Overview
DecentralPool.sol is the heart of the investment management system. It's an UUPS upgradeable, pausable, and reentrancy-guarded contract. Each instance manages a specific stablecoin investment pool.

2.2.2. Initialization Parameters
Passed to the initialize function, typically by the DecentralFactory:

// src/DecentralPool.sol
116: function initialize(
117: address \_factoryAddress,
118: address \_poolTokenAddress,
119: address \_stablecoinAddress,
120: uint256 \_fixedAPYBasisPoints, // e.g., 1800 for 18%
121: uint256 \_paymentFrequencyDays,
122: uint256 \_minimumInvestmentPeriodDays,
123: uint256 \_principalWithdrawalDelayHours,
124: uint256 \_minimumInvestmentAmount, // In stablecoin base units
125: uint256 \_maximumInvestmentAmount, // In stablecoin base units
126: address \_initialAdmin
127: )
•\_fixedAPYBasisPoints: APY represented in basis points (1/100th of 1%). E.g., 1800 means 18.00%.

•stablecoinDecimals is fetched from the \_stablecoinAddress contract.

2.2.3. State Variables
•factoryAddress: Address of the deploying DecentralFactory.

•poolToken: Instance of the PoolToken contract.

•stablecoin: Instance of the IERC20Decimals stablecoin contract.

•stablecoinDecimals: Decimals of the stablecoin.

•fixedAPYWad: The fixed APY, scaled by WAD (1e18). Calculated as \_fixedAPYBasisPoints.mulDivDown(WAD, BASIS_POINTS_DENOMINATOR).

•fixedDailyRateWad: Daily interest rate, scaled by WAD.

•paymentFrequencySeconds, minimumInvestmentPeriodSeconds, principalWithdrawalDelaySeconds: Time-based parameters converted to seconds.

•minimumInvestmentAmount, maximumInvestmentAmount: Deposit limits in stablecoin base units.

•Reward Accrual State:

•cumulativeRewardPerShare: (Scaled by REWARD_PRECISION = 1e27). Tracks total rewards accrued per unit of share since pool inception.

•lastUpdateTime: Timestamp of the last call to \_updateRewardAccrual.

•totalPrincipalShares: Total amount of stablecoin principal currently deposited and earning rewards in the pool.

•isShutdown: Boolean flag, if true, most pool operations are disabled.

•Withdrawal Request Mappings:

•mapping(uint256 => PrincipalWithdrawalRequest) public principalWithdrawalRequests;

•mapping(uint256 => YieldWithdrawalRequest) public yieldWithdrawalRequests;
Where structs are:

// src/DecentralPool.sol
34: struct PrincipalWithdrawalRequest {
35: uint256 amount; // Principal amount requested
36: uint256 requestTimestamp;
37: uint256 availableTimestamp;
38: bool exists;
39: bool approved;
40: }
41: struct YieldWithdrawalRequest {
42: uint256 amount; // Yield amount requested
43: uint256 requestTimestamp;
44: bool exists;
45: bool approved;
46: }
2.2.4. Roles
•ADMIN_ROLE: Can pause/unpause, set investment limits, shutdown the pool, and manage other roles.

•APPROVER_ROLE: Can approve pending yield and principal withdrawal requests.

•LIQUIDITY_PROVIDER_ROLE: Can add liquidity to the pool using addLiquidity().

•BORROWER_ROLE: Can withdraw funds from the pool using borrow().

•UPGRADER_ROLE: Can authorize contract upgrades.

2.2.5. Core Operations
A. Deposit Process (deposit, depositWithPermit, \_deposit)

1.  User calls deposit(uint256 \_amount) or depositWithPermit(...).

2.  Input Validations: \_amount vs minimumInvestmentAmount / maximumInvestmentAmount, not paused, not shutdown.

3.  \_updateRewardAccrual() is called to bring reward calculations up-to-date before the new deposit affects totalPrincipalShares.

4.  The initial rewardDebt for the new LP token is calculated:

// src/DecentralPool.sol
246: uint256 \_cumulativeRewardPerShare = cumulativeRewardPerShare;
247: uint256 debt = FixedPointMathLib.mulDivDown(\_amount, \_cumulativeRewardPerShare, 1);
This debt is scaled by REWARD_PRECISION because \_cumulativeRewardPerShare is.

5.  totalPrincipalShares is increased by \_amount.

6.  Stablecoin \_amount is transferred from the user to the pool.

7.  poolToken.mint(investor, \_amount, address(this), debt) is called to issue an NFT to the investor. address(this) is the pool address, debt is the initial reward debt.

B. Yield Accrual (\_updateRewardAccrual, pendingRewards)
This logic is critical and is detailed in Section 3.

•\_updateRewardAccrual():

•Calculates timeElapsed = block.timestamp - lastUpdateTime.

•Calculates rewardAccrued for the period using Accountant.calculateYield(totalPrincipalShares, fixedAPYWad, lastUpdateTime, block.timestamp).

•Calculates rewardIncreasePerShare using Accountant.calculateRewardPerShareIncrease(rewardAccrued, totalPrincipalShares).

•Adds this increase to cumulativeRewardPerShare.

•Updates lastUpdateTime to block.timestamp.

// src/DecentralPool.sol
193: rewardAccrued = Accountant.calculateYield(\_totalPrincipalShares, fixedAPYWad, \_lastUpdateTime, block.timestamp);
194: if (rewardAccrued > 0) {
195: uint256 rewardIncreasePerShare =
196: Accountant.calculateRewardPerShareIncrease(rewardAccrued, \_totalPrincipalShares);
197: cumulativeRewardPerShare = cumulativeRewardPerShare + rewardIncreasePerShare;
// ...
200: lastUpdateTime = block.timestamp;
•pendingRewards(uint256 \_tokenId): (View function)

•Simulates \_updateRewardAccrual to get the current \_cumulativeRewardPerShare.

•Retrieves TokenInfo for \_tokenId.

•Calculates pending rewards:
totalEarnedScaled = token.principalAmount \* \_cumulativeRewardPerShare (conceptually, actual math uses FixedPointMathLib.mulDivDown).
pendingRewardsScaled = totalEarnedScaled - token.rewardDebt.
Returns pendingRewardsScaled / REWARD_PRECISION.

// src/DecentralPool.sol
224: uint256 totalEarnedScaled = FixedPointMathLib.mulDivDown(token.principalAmount, \_cumulativeRewardPerShare, 1);
225: if (totalEarnedScaled <= token.rewardDebt) {
226: return 0;
227: }
228: uint256 pendingRewardsScaled = totalEarnedScaled - token.rewardDebt;
229: return pendingRewardsScaled / REWARD_PRECISION;
C. Yield Withdrawal Process (requestYieldWithdrawal, approveYieldWithdrawal, executeYieldWithdrawal)

1.  Request (requestYieldWithdrawal):

•Investor calls requestYieldWithdrawal(\_tokenId).

•Checks: caller owns token, no existing request, token belongs to this pool, block.timestamp >= token.lastYieldPayoutTime + paymentFrequencySeconds.

•Calls \_updateRewardAccrual().

•Calculates yieldToWithdraw similar to pendingRewards.

•Creates a YieldWithdrawalRequest entry for the token.

2.  Approval (approveYieldWithdrawal, batchApproveYieldWithdrawals):

•An address with APPROVER_ROLE calls approveYieldWithdrawal(\_tokenId).

•Sets request.approved = true.

3.  Execution (executeYieldWithdrawal):

•Investor calls executeYieldWithdrawal(\_tokenId).

•Checks: caller owns token, request exists, request approved, sufficient pool liquidity.

•Calls \_updateRewardAccrual().

•Recalculates pending yield as a sanity check against the requested amount.

•Deletes the YieldWithdrawalRequest.

•Updates PoolToken state:

•New rewardDebt = token.rewardDebt + (yieldToWithdraw \* REWARD_PRECISION).

•Calls poolToken.updateRewardDebt(\_tokenId, newRewardDebt).

•Calls poolToken.updateLastYieldPayoutTime(\_tokenId, block.timestamp).

•Transfers yieldToWithdraw stablecoins to the investor.

D. Principal Withdrawal Process (requestPrincipalWithdrawal, approvePrincipalWithdrawal, executePrincipalWithdrawal)

1.  Request (requestPrincipalWithdrawal):

•Investor calls requestPrincipalWithdrawal(\_tokenId).

•Checks: caller owns token, no existing request, token belongs to this pool, block.timestamp >= token.createdAt + minimumInvestmentPeriodSeconds.

•principalToRequest = token.principalAmount - token.principalRedeemed.

•Calls \_updateRewardAccrual() (principal continues to earn yield until execution).

•Creates a PrincipalWithdrawalRequest with availableTimestamp = block.timestamp + principalWithdrawalDelaySeconds.

2.  Approval (approvePrincipalWithdrawal, batchApprovePrincipalWithdrawals):

•An address with APPROVER_ROLE calls approvePrincipalWithdrawal(\_tokenId).

•Sets request.approved = true.

3.  Execution (executePrincipalWithdrawal):

•Investor calls executePrincipalWithdrawal(\_tokenId).

•Checks: caller owns token, request exists, block.timestamp >= request.availableTimestamp, request approved, sufficient pool liquidity.

•Deletes the PrincipalWithdrawalRequest.

•Calls poolToken.recordPrincipalRedemption(\_tokenId, amountToWithdraw).

•Transfers amountToWithdraw stablecoins to the investor.

•If token.principalRedeemed == token.principalAmount (full withdrawal):

•Calls poolToken.burn(\_tokenId).

E. Liquidity/Borrowing Operations

•addLiquidity(uint256 \_amount):

•Callable by LIQUIDITY_PROVIDER_ROLE.

•Transfers \_amount of stablecoin from msg.sender to the pool. This increases the pool's balance to pay yields or allow borrowing.

•borrow(uint256 \_amount):

•Callable by BORROWER_ROLE.

•Transfers \_amount of stablecoin from the pool to msg.sender.

•Requires sufficient balance in the pool.

•repay(uint256 \_amount):

•Callable by anyone.

•Transfers \_amount of stablecoin from msg.sender to the pool, replenishing borrowed funds or adding to general liquidity.

2.3. DecentralFactory (Pool Deployment)
2.3.1. Overview
DecentralFactory.sol is an UUPS upgradeable contract used to create and track DecentralPool instances. It ensures that pools are created with a consistent, audited implementation.

2.3.2. Key Functions
•initialize(address \_poolTokenAddress, address \_poolImplementationAddress, address \_initialAdmin): Sets the PoolToken contract address, the logic contract address for DecentralPool clones, and the initial admin.

•createPool(...):

•Callable by POOL_CREATOR_ROLE.

•Takes parameters for the new pool (stablecoin, APY, etc.).

•Deploys a new ERC1967Proxy for DecentralPool, using the stored poolImplementation as the logic contract.

•The initialize function of the new DecentralPool proxy is called with the provided parameters, plus address(this) (factory address), poolToken address, and \_msgSender() (the pool creator) as the initial admin for that specific pool.

•Calls PoolToken(poolToken).registerPool(poolProxyAddress) to grant the new pool POOL_ROLE and BURNER_ROLE on the PoolToken contract. This requires the factory to have ADMIN_ROLE on PoolToken.

•Stores the new poolProxyAddress and emits PoolCreated.

// src/DecentralFactory.sol
142: bytes memory initData = abi.encodeWithSelector(
143: DecentralPool.initialize.selector,
144: address(this), // Pass factory address
145: poolToken, // Pass pool token address
// ... other pool parameters ...
153: \_msgSender() // Pass the initial admin for the pool (creator or factory admin)
154: );
156: ERC1967Proxy proxy = new ERC1967Proxy(poolImplementation, initData);
// ...
159: PoolToken(poolToken).registerPool(poolProxyAddress);
•setPoolImplementation(address \_newImplementationAddress): Admin function to update the logic contract address for new pools.

•setPoolToken(address \_poolTokenAddress): Admin function to update the PoolToken contract address.

2.3.3. Roles
•ADMIN_ROLE: Manages factory settings (pool implementation, pool token address) and can grant/revoke other roles.

•POOL_CREATOR_ROLE: Can call createPool() to deploy new DecentralPool instances.

•UPGRADER_ROLE: Can authorize contract upgrades for the factory itself.

2.4. Accountant Library (Financial Calculations)
2.4.1. Overview
Accountant.sol is a library providing pure functions for financial math, primarily using Solmate's FixedPointMathLib.

2.4.2. Constants
•WAD = 1e18: A fixed-point scaling factor (18 decimal places) for numbers representing rates or values that need precise fractional representation.

•REWARD_PRECISION = 1e27: A higher precision scaling factor (27 decimal places) used specifically for cumulativeRewardPerShare and rewardDebt to minimize rounding errors in reward distribution over many transactions and time.

•DAYS_PER_YEAR = 365

•SECONDS_PER_YEAR = 31_536_000

2.4.3. Key Calculation Functions
•calculateDailyRateWad(uint256 \_apyWad):

•Returns \_apyWad / DAYS_PER_YEAR.

•return FixedPointMathLib.mulDivDown(\_apyWad, 1, DAYS_PER_YEAR);

•calculateYield(uint256 \_principal, uint256 \_apyWad, uint256 \_startTime, uint256 \_endTime):

•Calculates simple interest: Yield = Principal _ APY _ TimeFraction.

•timeDifferenceSeconds = \_endTime - \_startTime.

•timeFractionWad = timeDifferenceSeconds.mulDivDown(WAD, SECONDS_PER_YEAR); (Time fraction scaled by WAD)

•yieldEarned = \_principal.mulWadDown(\_apyWad).mulWadDown(timeFractionWad);

•mulWadDown(x) is equivalent to (self \* x) / WAD using fixed-point math.

•So, effectively: (\_principal _ \_apyWad / WAD) _ timeFractionWad / WAD.

// src/libraries/Accountant.sol
46: uint256 timeFractionWad = timeDifferenceSeconds.mulDivDown(WAD, SECONDS_PER_YEAR);
49: yieldEarned = \_principal.mulWadDown(\_apyWad).mulWadDown(timeFractionWad);
•calculateRewardPerShareIncrease(uint256 \_rewardAccrued, uint256 \_totalPrincipalShares):

•Calculates the increase in cumulativeRewardPerShare.

•Returns (\_rewardAccrued \* REWARD_PRECISION) / \_totalPrincipalShares.

•return \_rewardAccrued.mulDivDown(REWARD_PRECISION, \_totalPrincipalShares);

3. Core Protocol Mechanics and Calculations
   3.1. Fixed-Point Arithmetic (WAD and Reward Precision)
   The protocol uses fixed-point arithmetic to handle fractional numbers, essential for financial calculations like interest rates and reward shares.

•WAD (1e18): Used for scaling APY rates and general financial values requiring 18 decimal places of precision. Operations like mulWadDown(x) effectively perform (value \* x) / 1e18.

•REWARD_PRECISION (1e27): Used for cumulativeRewardPerShare and rewardDebt. This higher precision (27 decimal places) is critical to accurately track and distribute rewards among many users over long periods, minimizing cumulative rounding errors.

3.2. APY and Daily Rate
The fixedAPYWad in DecentralPool is the annual percentage yield scaled by WAD. For example, an 18% APY is stored as 0.18 \* 1e18.
The daily rate can be derived if needed, as shown in Accountant.calculateDailyRateWad, though the primary yield calculation uses the APY directly with a time fraction of the year.

3.3. Yield Generation (Accountant.calculateYield)
As detailed in Section 2.4.3, yield is calculated based on the principal, the APY, and the duration for which the principal was active.
yieldEarned = principal _ (apy / WAD) _ (time_elapsed_seconds / seconds_in_year) (conceptual formula, actual uses WAD-scaled math).

3.4. Reward Distribution Model (Per Share Logic)
To ensure fair distribution of rewards to LPs who may enter and exit the pool at different times, the protocol uses a standard "rewards per share" model.

3.4.1. cumulativeRewardPerShare
This state variable in DecentralPool (scaled by REWARD_PRECISION) represents the total amount of rewards that one unit of principal share would have earned since the pool's inception (or last major accounting event). It's updated in \_updateRewardAccrual whenever rewards are generated for the totalPrincipalShares.
Increase = (Total Rewards Accrued During Period \* REWARD_PRECISION) / Total Principal Shares During Period.

3.4.2. rewardDebt
This state variable in PoolToken.TokenInfo (scaled by REWARD_PRECISION) tracks how much reward (per share, effectively) has already been accounted for or "paid out" to this specific LP token.

•On Deposit: When a new LP token is minted, its rewardDebt is set to principalDeposited \* currentCumulativeRewardPerShare. This ensures the new LP doesn't claim rewards accrued before their deposit.

// src/DecentralPool.sol (\_deposit calls PoolToken.mint with this debt)
247: uint256 debt = FixedPointMathLib.mulDivDown(\_amount, \_cumulativeRewardPerShare, 1);
Note: \_cumulativeRewardPerShare is already scaled by REWARD_PRECISION. \_amount is the principal. FixedPointMathLib.mulDivDown(X, Y, Z) computes X _ Y / Z. Here Z=1 is used to scale \_amount by \_cumulativeRewardPerShare, effectively making debt = \_amount _ \_cumulativeRewardPerShare.

•On Yield Withdrawal: When an LP withdraws yield, their rewardDebt is increased by the amount of scaled rewards they claimed. This prevents them from claiming the same rewards again.

// src/DecentralPool.sol (executeYieldWithdrawal)
355: uint256 newRewardDebt = token.rewardDebt + (yieldToWithdraw _ REWARD_PRECISION);
356: poolToken.updateRewardDebt(\_tokenId, newRewardDebt);
3.4.3. Calculating Pending Rewards for a User
The pending rewards for an LP token are calculated as:
Earned = Token's Principal _ currentCumulativeRewardPerShare
Pending Unscaled Rewards = (Earned - Token's rewardDebt) / REWARD_PRECISION
This calculation is performed in DecentralPool.pendingRewards().

3.5. State Updates (\_updateRewardAccrual)
The \_updateRewardAccrual() function in DecentralPool is crucial. It MUST be called before any operation that:

•Changes totalPrincipalShares (e.g., deposit, principal withdrawal execution).

•Reads cumulativeRewardPerShare to calculate pending rewards or new rewardDebt (e.g., deposit, yield withdrawal request).
This function ensures that cumulativeRewardPerShare and lastUpdateTime are current before subsequent calculations depend on them.

4. Key User Flows and Scenarios
   4.1. Investor Deposits Funds
1. Approval (User Wallet): Investor approves the DecentralPool contract to spend their stablecoins.

1. Deposit (User -> DecentralPool): Investor calls DecentralPool.deposit(amount).

•The pool calls \_updateRewardAccrual() to update its global reward state.

•The pool calculates the initial rewardDebt for the new position: debt = amount \* cumulativeRewardPerShare (scaled).

•The pool transfers amount stablecoins from the investor.

•The pool increments totalPrincipalShares by amount.

•The pool calls PoolToken.mint(investor, amount, poolAddress, debt) to create an LP NFT.

3.  Outcome: Investor receives an LP NFT. Their amount is added to the pool. totalPrincipalShares and cumulativeRewardPerShare are updated.

    4.2. Investor Claims Accrued Yield

1.  Time Passes: Yield accrues in the pool, reflected by increases in cumulativeRewardPerShare.

1.  Request (User -> DecentralPool): Investor calls requestYieldWithdrawal(tokenId).

•Pool checks eligibility (payment frequency, token ownership).

•Pool calculates claimable yield based on current cumulativeRewardPerShare, token's principalAmount, and token's rewardDebt.

•A YieldWithdrawalRequest is created.

3.  Approval (Approver -> DecentralPool): An account with APPROVER_ROLE calls approveYieldWithdrawal(tokenId).

4.  Liquidity Check (Implicit/Admin Action): Sufficient stablecoins must be in the pool to cover the withdrawal. This may come from repayments by borrowers or addLiquidity calls.

5.  Execute (User -> DecentralPool): Investor calls executeYieldWithdrawal(tokenId).

•Pool verifies approval and liquidity.

•Pool transfers stablecoins to the investor.

•Pool updates the token's rewardDebt in PoolToken (increases it by rewards withdrawn, scaled).

•Pool updates lastYieldPayoutTime for the token in PoolToken.

•The YieldWithdrawalRequest is deleted.

4.3. Investor Withdraws Principal

1.  Time Passes: Minimum investment period must be met.

2.  Request (User -> DecentralPool): Investor calls requestPrincipalWithdrawal(tokenId).

•Pool checks eligibility (min investment period, token ownership).

•A PrincipalWithdrawalRequest is created, noting the amount (remaining principal) and availableTimestamp (after delay).

3.  Approval (Approver -> DecentralPool): An account with APPROVER_ROLE calls approvePrincipalWithdrawal(tokenId).

4.  Delay Period: Investor waits until block.timestamp >= availableTimestamp.

5.  Liquidity Check (Implicit/Admin Action): Sufficient stablecoins must be in the pool.

6.  Execute (User -> DecentralPool): Investor calls executePrincipalWithdrawal(tokenId).

•Pool verifies approval, delay, and liquidity.

•Pool transfers stablecoins to the investor.

•Pool calls PoolToken.recordPrincipalRedemption(tokenId, amountWithdrawn) to update principalRedeemed.

•If principalRedeemed == principalAmount, the pool calls PoolToken.burn(tokenId).

•The PrincipalWithdrawalRequest is deleted.

4.4. Multiple Investors and Reward Fairness
Consider two investors:

•Alice deposits 1000 USDT at T0. cumulativeRewardPerShare is C0. Her rewardDebt is 1000 \* C0.

•Time passes to T1. cumulativeRewardPerShare becomes C1 (C1 > C0).

•Bob deposits 500 USDT at T1. His rewardDebt is 500 \* C1. This correctly accounts for the fact that Bob should not earn rewards accrued between T0 and T1.

•Alice's pending rewards at T1 (before Bob deposits) are (1000 _ C1 - 1000 _ C0) / REWARD_PRECISION.

•If Alice withdraws yield at T2 (cumulativeRewardPerShare is C2), she claims rewards based on C2 and her old rewardDebt. Her rewardDebt is then updated to 1000 \* C2.

5. Role-Based Access Control
   5.1. Overview
   The protocol extensively uses OpenZeppelin's AccessControlUpgradeable.sol. Roles are defined as bytes32 constants (e.g., keccak256("ADMIN_ROLE")). Each contract (PoolToken, DecentralPool, DecentralFactory) manages its own set of roles and permissions.

5.2. Key Roles and Permissions
(Summarized from Section 2 descriptions for each contract)

•PoolToken Roles:

•ADMIN_ROLE: Manages PoolToken settings, registers pools.

•POOL_ROLE: For DecentralPool instances to mint/update tokens.

•BURNER_ROLE: For DecentralPool instances (or admin) to burn tokens.

•UPGRADER_ROLE: For PoolToken upgrades.

•DecentralPool Roles:

•ADMIN_ROLE: Manages pool settings, pause/shutdown, role administration within the pool.

•APPROVER_ROLE: Approves withdrawal requests.

•LIQUIDITY_PROVIDER_ROLE: Adds liquidity via addLiquidity().

•BORROWER_ROLE: Borrows funds via borrow().

•UPGRADER_ROLE: For DecentralPool upgrades.

•DecentralFactory Roles:

•ADMIN_ROLE: Manages factory settings, role administration within the factory.

•POOL_CREATOR_ROLE: Creates new DecentralPool instances.

•UPGRADER_ROLE: For DecentralFactory upgrades.

During deployment (Deploy.s.sol), initial admin roles are typically granted to the deployer. The DecentralFactory is granted ADMIN_ROLE on PoolToken so it can call PoolToken.registerPool() when creating new pools. Each new DecentralPool instance has its own admin, typically set to the POOL_CREATOR_ROLE caller during pool creation.

6. Upgradability
   6.1. UUPS Proxy Pattern
   All main contracts (PoolToken, DecentralPool, DecentralFactory) are UUPS (Universal Upgradeable Proxy Standard) upgradeable.

•They inherit UUPSUpgradeable.sol.

•They implement an \_authorizeUpgrade(address newImplementation) internal function. This function is restricted by onlyRole(UPGRADER_ROLE), meaning only an address with the UPGRADER_ROLE can approve an upgrade to a newImplementation.

•The upgrade mechanism itself (e.g., calling upgradeTo() on the proxy) is standard for UUPS proxies and typically managed by the UPGRADER_ROLE holder.
