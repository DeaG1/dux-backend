/**
 * Program IDL in camelCase format in order to be used in JS/TS.
 *
 * Note that this is only a type helper and is not the actual IDL. The original
 * IDL can be found at `target/idl/decentral_pool.json`.
 */
export type DecentralPool = {
  "address": "k1mukvZJ6T38wPw7Ti7AKko4BQ8GR5PyUNufKFUPWTx",
  "metadata": {
    "name": "decentralPool",
    "version": "0.1.0",
    "spec": "0.1.0",
    "description": "Decentral Pool Program"
  },
  "instructions": [
    {
      "name": "addLiquidity",
      "docs": [
        "Add liquidity to the pool"
      ],
      "discriminator": [
        181,
        157,
        89,
        67,
        143,
        182,
        52,
        72
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "liquidityProvider",
          "docs": [
            "The liquidity provider (must have LiquidityProvider role)"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "liquidityProviderRoleAssignment",
          "docs": [
            "Required for liquidity provider role validation"
          ],
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "const",
                "value": [
                  108,
                  105,
                  113,
                  117,
                  105,
                  100,
                  105,
                  116,
                  121,
                  95,
                  112,
                  114,
                  111,
                  118,
                  105,
                  100,
                  101,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "liquidityProvider"
              }
            ]
          }
        },
        {
          "name": "liquidityProviderUsdcAta",
          "docs": [
            "The liquidity provider's token account"
          ],
          "writable": true
        },
        {
          "name": "poolVault",
          "docs": [
            "The pool's vault to receive the liquidity"
          ],
          "writable": true
        },
        {
          "name": "usdcMint",
          "docs": [
            "The mint of the token being deposited"
          ]
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "approvePrincipalWithdrawal",
      "docs": [
        "Approve a principal withdrawal request"
      ],
      "discriminator": [
        33,
        254,
        253,
        167,
        21,
        36,
        107,
        200
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "nftMint",
          "docs": [
            "The NFT mint for the LP position"
          ]
        },
        {
          "name": "nftMetadata",
          "docs": [
            "The metadata account for the LP position"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  108,
                  112,
                  95,
                  110,
                  102,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "withdrawalRequest",
          "docs": [
            "The withdrawal request to be approved"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  114,
                  105,
                  110,
                  99,
                  105,
                  112,
                  97,
                  108,
                  95,
                  119,
                  105,
                  116,
                  104,
                  100,
                  114,
                  97,
                  119,
                  97,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "approver",
          "docs": [
            "The approver (must have Approver role)"
          ],
          "signer": true
        },
        {
          "name": "approverRoleAssignment",
          "docs": [
            "Required for approver role validation"
          ],
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "const",
                "value": [
                  97,
                  112,
                  112,
                  114,
                  111,
                  118,
                  101,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "approver"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "approveYieldWithdrawal",
      "docs": [
        "Approve a yield withdrawal request"
      ],
      "discriminator": [
        82,
        42,
        20,
        143,
        22,
        18,
        235,
        7
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "nftMint",
          "docs": [
            "The NFT mint for the LP position"
          ]
        },
        {
          "name": "nftMetadata",
          "docs": [
            "The metadata account for the LP position"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  108,
                  112,
                  95,
                  110,
                  102,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "withdrawalRequest",
          "docs": [
            "The withdrawal request to be approved"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  121,
                  105,
                  101,
                  108,
                  100,
                  95,
                  119,
                  105,
                  116,
                  104,
                  100,
                  114,
                  97,
                  119,
                  97,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "approver",
          "docs": [
            "The approver (must have Approver role)"
          ],
          "signer": true
        },
        {
          "name": "approverRoleAssignment",
          "docs": [
            "Required for approver role validation"
          ],
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "const",
                "value": [
                  97,
                  112,
                  112,
                  114,
                  111,
                  118,
                  101,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "approver"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "batchApprovePrincipalWithdrawals",
      "docs": [
        "Batch approve multiple principal withdrawal requests"
      ],
      "discriminator": [
        17,
        31,
        215,
        252,
        16,
        253,
        139,
        121
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "admin",
          "docs": [
            "The pool authority that can approve withdrawals"
          ],
          "signer": true
        }
      ],
      "args": [
        {
          "name": "nftMints",
          "type": {
            "vec": "pubkey"
          }
        }
      ]
    },
    {
      "name": "batchApproveYieldWithdrawals",
      "docs": [
        "Batch approve multiple yield withdrawal requests"
      ],
      "discriminator": [
        100,
        232,
        1,
        172,
        101,
        83,
        187,
        43
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "admin",
          "docs": [
            "The pool authority that can approve withdrawals"
          ],
          "signer": true
        }
      ],
      "args": [
        {
          "name": "nftMints",
          "type": {
            "vec": "pubkey"
          }
        }
      ]
    },
    {
      "name": "borrow",
      "docs": [
        "Borrow funds from the pool"
      ],
      "discriminator": [
        228,
        253,
        131,
        202,
        207,
        116,
        89,
        18
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "borrower",
          "docs": [
            "The borrower (must have Borrower role)"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "borrowerRoleAssignment",
          "docs": [
            "Required for borrower role validation"
          ],
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "const",
                "value": [
                  98,
                  111,
                  114,
                  114,
                  111,
                  119,
                  101,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "borrower"
              }
            ]
          }
        },
        {
          "name": "borrowerUsdcAta",
          "docs": [
            "The borrower's token account to receive the borrowed funds"
          ],
          "writable": true
        },
        {
          "name": "poolVault",
          "docs": [
            "The pool's vault to send the borrowed funds from"
          ],
          "writable": true
        },
        {
          "name": "usdcMint",
          "docs": [
            "The mint of the token being borrowed"
          ]
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "burnNft",
      "docs": [
        "Burn an NFT that represents a fully redeemed LP position"
      ],
      "discriminator": [
        119,
        13,
        183,
        17,
        194,
        243,
        38,
        31
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "nftMint",
          "docs": [
            "The NFT mint to burn"
          ],
          "writable": true
        },
        {
          "name": "nftMetadata",
          "docs": [
            "The LP NFT metadata account"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  108,
                  112,
                  95,
                  110,
                  102,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "nftAta",
          "docs": [
            "The token account holding the NFT"
          ],
          "writable": true
        },
        {
          "name": "metadataAccount",
          "docs": [
            "The metadata account for the NFT"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  109,
                  101,
                  116,
                  97,
                  100,
                  97,
                  116,
                  97
                ]
              },
              {
                "kind": "account",
                "path": "metadataProgram"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ],
            "program": {
              "kind": "account",
              "path": "metadataProgram"
            }
          }
        },
        {
          "name": "owner",
          "docs": [
            "The owner of the NFT (can be the owner or admin with NftBurner role)"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "nftBurnerRoleAssignment",
          "docs": [
            "Optional: NftBurner role assignment if admin is burning (not required if owner is burning)"
          ],
          "optional": true
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "metadataProgram",
          "address": "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "deposit",
      "docs": [
        "Deposit funds into the pool and receive an LP NFT"
      ],
      "discriminator": [
        242,
        35,
        198,
        137,
        82,
        225,
        242,
        182
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "nftMint",
          "docs": [
            "The NFT mint for the LP position (must be a new keypair)"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "nftMetadata",
          "docs": [
            "The metadata account for the LP position"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  108,
                  112,
                  95,
                  110,
                  102,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "liquidityProviderTokenAta",
          "docs": [
            "The user's token account to receive the NFT"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "liquidityProvider"
              },
              {
                "kind": "const",
                "value": [
                  6,
                  221,
                  246,
                  225,
                  215,
                  101,
                  161,
                  147,
                  217,
                  203,
                  225,
                  70,
                  206,
                  235,
                  121,
                  172,
                  28,
                  180,
                  133,
                  237,
                  95,
                  91,
                  55,
                  145,
                  58,
                  140,
                  245,
                  133,
                  126,
                  255,
                  0,
                  169
                ]
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "liquidityProviderUsdcAta",
          "docs": [
            "The user's token account to send the deposit from"
          ],
          "writable": true
        },
        {
          "name": "poolVault",
          "docs": [
            "The pool's vault to receive the deposit"
          ],
          "writable": true
        },
        {
          "name": "usdcMint",
          "docs": [
            "The mint of the token being deposited"
          ]
        },
        {
          "name": "liquidityProvider",
          "docs": [
            "The user making the deposit"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        },
        {
          "name": "rent",
          "address": "SysvarRent111111111111111111111111111111111"
        },
        {
          "name": "metadata",
          "writable": true
        },
        {
          "name": "masterEdition",
          "writable": true
        },
        {
          "name": "metadataProgram",
          "address": "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "executePrincipalWithdrawal",
      "docs": [
        "Execute an approved principal withdrawal request"
      ],
      "discriminator": [
        202,
        147,
        32,
        116,
        73,
        243,
        116,
        250
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "nftMint",
          "docs": [
            "The NFT mint for the LP position"
          ]
        },
        {
          "name": "nftMetadata",
          "docs": [
            "The metadata account for the LP position"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  108,
                  112,
                  95,
                  110,
                  102,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "withdrawalRequest",
          "docs": [
            "The withdrawal request to be executed"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  114,
                  105,
                  110,
                  99,
                  105,
                  112,
                  97,
                  108,
                  95,
                  119,
                  105,
                  116,
                  104,
                  100,
                  114,
                  97,
                  119,
                  97,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "liquidityProviderUsdcAta",
          "docs": [
            "The user's token account to receive the withdrawal"
          ],
          "writable": true
        },
        {
          "name": "poolVault",
          "docs": [
            "The pool's vault to send the withdrawal from"
          ],
          "writable": true
        },
        {
          "name": "usdcMint",
          "docs": [
            "The mint of the token being withdrawn"
          ]
        },
        {
          "name": "liquidityProvider",
          "docs": [
            "The user executing the withdrawal"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        }
      ],
      "args": []
    },
    {
      "name": "executeYieldWithdrawal",
      "docs": [
        "Execute an approved yield withdrawal request"
      ],
      "discriminator": [
        48,
        2,
        238,
        194,
        84,
        218,
        161,
        87
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "nftMint",
          "docs": [
            "The NFT mint for the LP position"
          ]
        },
        {
          "name": "nftMetadata",
          "docs": [
            "The metadata account for the LP position"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  108,
                  112,
                  95,
                  110,
                  102,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "withdrawalRequest",
          "docs": [
            "The withdrawal request to be executed"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  121,
                  105,
                  101,
                  108,
                  100,
                  95,
                  119,
                  105,
                  116,
                  104,
                  100,
                  114,
                  97,
                  119,
                  97,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "liquidityProviderUsdcAta",
          "docs": [
            "The user's token account to receive the withdrawal"
          ],
          "writable": true
        },
        {
          "name": "poolVault",
          "docs": [
            "The pool's vault to send the withdrawal from"
          ],
          "writable": true
        },
        {
          "name": "usdcMint",
          "docs": [
            "The mint of the token being withdrawn"
          ]
        },
        {
          "name": "user",
          "docs": [
            "The user executing the withdrawal"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        }
      ],
      "args": []
    },
    {
      "name": "getLpPositionInfo",
      "discriminator": [
        10,
        64,
        29,
        237,
        64,
        92,
        83,
        4
      ],
      "accounts": [
        {
          "name": "nftMetadata",
          "docs": [
            "The LP NFT metadata account to query"
          ]
        },
        {
          "name": "metadataAccount",
          "docs": [
            "The metadata account for the LP position"
          ]
        }
      ],
      "args": [],
      "returns": {
        "defined": {
          "name": "lpPositionInfo"
        }
      }
    },
    {
      "name": "getPoolCount",
      "docs": [
        "Get the number of pools in the registry"
      ],
      "discriminator": [
        93,
        237,
        68,
        34,
        54,
        41,
        95,
        0
      ],
      "accounts": [
        {
          "name": "poolRegistry"
        }
      ],
      "args": [],
      "returns": "u64"
    },
    {
      "name": "getPoolToken",
      "docs": [
        "Get the pool token address"
      ],
      "discriminator": [
        171,
        121,
        249,
        57,
        228,
        63,
        217,
        197
      ],
      "accounts": [
        {
          "name": "poolRegistry"
        }
      ],
      "args": [
        {
          "name": "poolIndex",
          "type": "u64"
        }
      ],
      "returns": "pubkey"
    },
    {
      "name": "getPools",
      "docs": [
        "Get all pools in the registry"
      ],
      "discriminator": [
        180,
        74,
        52,
        191,
        198,
        212,
        38,
        60
      ],
      "accounts": [
        {
          "name": "poolRegistry"
        }
      ],
      "args": [],
      "returns": {
        "vec": "pubkey"
      }
    },
    {
      "name": "grantRole",
      "docs": [
        "Grant a role to an address (multiple addresses can have the same role)"
      ],
      "discriminator": [
        218,
        234,
        128,
        15,
        82,
        33,
        236,
        253
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "roleAssignment",
          "docs": [
            "The role assignment account to create"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "arg",
                "path": "role"
              },
              {
                "kind": "arg",
                "path": "assignee"
              }
            ]
          }
        },
        {
          "name": "admin",
          "docs": [
            "The admin granting the role (must have Admin role)"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "adminRoleAssignment",
          "docs": [
            "Required for admin role validation"
          ],
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "const",
                "value": [
                  97,
                  100,
                  109,
                  105,
                  110
                ]
              },
              {
                "kind": "account",
                "path": "admin"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "role",
          "type": {
            "defined": {
              "name": "role"
            }
          }
        },
        {
          "name": "assignee",
          "type": "pubkey"
        }
      ]
    },
    {
      "name": "initializePool",
      "docs": [
        "Initialize a new pool"
      ],
      "discriminator": [
        95,
        180,
        10,
        172,
        84,
        174,
        232,
        40
      ],
      "accounts": [
        {
          "name": "admin",
          "writable": true,
          "signer": true
        },
        {
          "name": "pool",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "usdcMint"
              }
            ]
          }
        },
        {
          "name": "usdcMint"
        },
        {
          "name": "poolVault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "const",
                "value": [
                  6,
                  221,
                  246,
                  225,
                  215,
                  101,
                  161,
                  147,
                  217,
                  203,
                  225,
                  70,
                  206,
                  235,
                  121,
                  172,
                  28,
                  180,
                  133,
                  237,
                  95,
                  91,
                  55,
                  145,
                  58,
                  140,
                  245,
                  133,
                  126,
                  255,
                  0,
                  169
                ]
              },
              {
                "kind": "account",
                "path": "usdcMint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        },
        {
          "name": "rent",
          "address": "SysvarRent111111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "fixedApyBasisPoints",
          "type": "u128"
        },
        {
          "name": "paymentFrequencyDays",
          "type": "u64"
        },
        {
          "name": "minimumInvestmentPeriodDays",
          "type": "u64"
        },
        {
          "name": "principalWithdrawalDelayHours",
          "type": "u64"
        },
        {
          "name": "minimumInvestmentAmount",
          "type": "u64"
        },
        {
          "name": "maximumInvestmentAmount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "initializePoolRegistry",
      "docs": [
        "Initialize the pool registry"
      ],
      "discriminator": [
        109,
        119,
        17,
        241,
        165,
        19,
        176,
        175
      ],
      "accounts": [
        {
          "name": "poolRegistry",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108,
                  95,
                  114,
                  101,
                  103,
                  105,
                  115,
                  116,
                  114,
                  121
                ]
              }
            ]
          }
        },
        {
          "name": "initialPoolCreatorRole",
          "docs": [
            "The initial admin role assignment account to create"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "poolRegistry"
              },
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108,
                  95,
                  99,
                  114,
                  101,
                  97,
                  116,
                  111,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "authority"
              }
            ]
          }
        },
        {
          "name": "authority",
          "writable": true,
          "signer": true
        },
        {
          "name": "poolTokenMint"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "initializeRoles",
      "docs": [
        "Initialize roles configuration for a pool"
      ],
      "discriminator": [
        164,
        43,
        91,
        219,
        220,
        247,
        50,
        96
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "adminRoleAssignment",
          "docs": [
            "The admin role assignment account to create"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "const",
                "value": [
                  97,
                  100,
                  109,
                  105,
                  110
                ]
              },
              {
                "kind": "account",
                "path": "admin"
              }
            ]
          }
        },
        {
          "name": "admin",
          "docs": [
            "The authority that will become the initial admin"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "pause",
      "docs": [
        "Pause the pool"
      ],
      "discriminator": [
        211,
        22,
        221,
        251,
        74,
        121,
        193,
        47
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "admin",
          "docs": [
            "The admin (must have Admin role)"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "adminRoleAssignment",
          "docs": [
            "Required for admin role validation"
          ],
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "const",
                "value": [
                  97,
                  100,
                  109,
                  105,
                  110
                ]
              },
              {
                "kind": "account",
                "path": "admin"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": []
    },
    {
      "name": "pendingRewards",
      "docs": [
        "Get pending rewards"
      ],
      "discriminator": [
        114,
        17,
        202,
        20,
        98,
        103,
        131,
        55
      ],
      "accounts": [
        {
          "name": "pool"
        },
        {
          "name": "nftMetadata"
        }
      ],
      "args": [],
      "returns": "u64"
    },
    {
      "name": "registerPool",
      "docs": [
        "Register a pool with the token collection"
      ],
      "discriminator": [
        85,
        229,
        114,
        47,
        75,
        145,
        166,
        100
      ],
      "accounts": [
        {
          "name": "poolRegistry",
          "writable": true
        },
        {
          "name": "pool",
          "docs": [
            "The pool to register"
          ]
        },
        {
          "name": "admin",
          "docs": [
            "The admin registering the pool (must have PoolCreator role)"
          ],
          "signer": true
        },
        {
          "name": "poolCreatorRoleAssignment",
          "docs": [
            "Required for PoolCreator role validation"
          ],
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "poolRegistry"
              },
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108,
                  95,
                  99,
                  114,
                  101,
                  97,
                  116,
                  111,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "admin"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": []
    },
    {
      "name": "repay",
      "docs": [
        "Repay borrowed funds to the pool"
      ],
      "discriminator": [
        234,
        103,
        67,
        82,
        208,
        234,
        219,
        166
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "liquidityProviderUsdcAta",
          "docs": [
            "The user's token account containing the repayment amount"
          ],
          "writable": true
        },
        {
          "name": "poolVault",
          "docs": [
            "The pool's vault to receive the repayment"
          ],
          "writable": true
        },
        {
          "name": "usdcMint",
          "docs": [
            "The mint of the token being repaid"
          ]
        },
        {
          "name": "liquidityProvider",
          "docs": [
            "The user making the repayment"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "requestPrincipalWithdrawal",
      "docs": [
        "Request to withdraw principal from the pool"
      ],
      "discriminator": [
        50,
        197,
        235,
        172,
        152,
        174,
        162,
        67
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "nftMint",
          "docs": [
            "The NFT mint for the LP position"
          ]
        },
        {
          "name": "nftMetadata",
          "docs": [
            "The metadata account for the LP position"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  108,
                  112,
                  95,
                  110,
                  102,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "withdrawalRequest",
          "docs": [
            "The withdrawal request account to be created"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  114,
                  105,
                  110,
                  99,
                  105,
                  112,
                  97,
                  108,
                  95,
                  119,
                  105,
                  116,
                  104,
                  100,
                  114,
                  97,
                  119,
                  97,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "liquidityProvider",
          "docs": [
            "The user requesting the withdrawal"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "rent",
          "address": "SysvarRent111111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "requestYieldWithdrawal",
      "docs": [
        "Request to withdraw yield from the pool"
      ],
      "discriminator": [
        27,
        250,
        132,
        53,
        80,
        214,
        209,
        110
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "nftMint",
          "docs": [
            "The NFT mint for the LP position"
          ]
        },
        {
          "name": "nftMetadata",
          "docs": [
            "The metadata account for the LP position"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  108,
                  112,
                  95,
                  110,
                  102,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "withdrawalRequest",
          "docs": [
            "The withdrawal request account to be created"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  121,
                  105,
                  101,
                  108,
                  100,
                  95,
                  119,
                  105,
                  116,
                  104,
                  100,
                  114,
                  97,
                  119,
                  97,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "account",
                "path": "nftMint"
              }
            ]
          }
        },
        {
          "name": "liquidityProvider",
          "docs": [
            "The user requesting the withdrawal"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "rent",
          "address": "SysvarRent111111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "revokeRole",
      "docs": [
        "Revoke a role from an address"
      ],
      "discriminator": [
        179,
        232,
        2,
        180,
        48,
        227,
        82,
        7
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "roleAssignment",
          "docs": [
            "The role assignment account to close"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "arg",
                "path": "role"
              },
              {
                "kind": "arg",
                "path": "assignee"
              }
            ]
          }
        },
        {
          "name": "admin",
          "docs": [
            "The admin revoking the role (must have Admin role)"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "adminRoleAssignment",
          "docs": [
            "Required for admin role validation"
          ],
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "const",
                "value": [
                  97,
                  100,
                  109,
                  105,
                  110
                ]
              },
              {
                "kind": "account",
                "path": "admin"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "role",
          "type": {
            "defined": {
              "name": "role"
            }
          }
        },
        {
          "name": "assignee",
          "type": "pubkey"
        }
      ]
    },
    {
      "name": "setInvestmentLimits",
      "docs": [
        "Set investment limits"
      ],
      "discriminator": [
        252,
        158,
        221,
        247,
        42,
        176,
        99,
        218
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "authority",
          "writable": true,
          "signer": true,
          "relations": [
            "pool"
          ]
        }
      ],
      "args": [
        {
          "name": "minInvestment",
          "type": "u64"
        },
        {
          "name": "maxInvestment",
          "type": "u64"
        }
      ]
    },
    {
      "name": "setPoolImplementation",
      "docs": [
        "Set the pool implementation program ID for factory operations"
      ],
      "discriminator": [
        132,
        30,
        211,
        231,
        41,
        125,
        75,
        144
      ],
      "accounts": [
        {
          "name": "poolRegistry",
          "docs": [
            "The pool registry that stores factory configuration"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108,
                  95,
                  114,
                  101,
                  103,
                  105,
                  115,
                  116,
                  114,
                  121
                ]
              }
            ]
          }
        },
        {
          "name": "admin",
          "docs": [
            "The admin authority that can update the pool implementation"
          ],
          "signer": true
        }
      ],
      "args": [
        {
          "name": "newImplementation",
          "type": "pubkey"
        }
      ]
    },
    {
      "name": "setPoolToken",
      "docs": [
        "Set the pool token collection address for LP NFTs"
      ],
      "discriminator": [
        78,
        48,
        245,
        13,
        61,
        179,
        191,
        52
      ],
      "accounts": [
        {
          "name": "poolRegistry",
          "docs": [
            "The pool registry that stores factory configuration"
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108,
                  95,
                  114,
                  101,
                  103,
                  105,
                  115,
                  116,
                  114,
                  121
                ]
              }
            ]
          }
        },
        {
          "name": "admin",
          "docs": [
            "The admin authority that can update the pool token"
          ],
          "signer": true
        }
      ],
      "args": [
        {
          "name": "newPoolToken",
          "type": "pubkey"
        }
      ]
    },
    {
      "name": "shutdown",
      "docs": [
        "Shutdown the pool"
      ],
      "discriminator": [
        146,
        204,
        241,
        213,
        86,
        21,
        253,
        211
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "admin",
          "docs": [
            "The admin (must have Admin role)"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "adminRoleAssignment",
          "docs": [
            "Required for admin role validation"
          ],
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "const",
                "value": [
                  97,
                  100,
                  109,
                  105,
                  110
                ]
              },
              {
                "kind": "account",
                "path": "admin"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": []
    },
    {
      "name": "unpause",
      "docs": [
        "Unpause the pool"
      ],
      "discriminator": [
        169,
        144,
        4,
        38,
        10,
        141,
        188,
        255
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        },
        {
          "name": "admin",
          "docs": [
            "The admin (must have Admin role)"
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "adminRoleAssignment",
          "docs": [
            "Required for admin role validation"
          ],
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  111,
                  108,
                  101,
                  95,
                  97,
                  115,
                  115,
                  105,
                  103,
                  110,
                  109,
                  101,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              },
              {
                "kind": "const",
                "value": [
                  97,
                  100,
                  109,
                  105,
                  110
                ]
              },
              {
                "kind": "account",
                "path": "admin"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": []
    },
    {
      "name": "unregisterPool",
      "docs": [
        "Unregister a pool from the token collection"
      ],
      "discriminator": [
        10,
        168,
        80,
        155,
        162,
        107,
        90,
        120
      ],
      "accounts": [
        {
          "name": "poolRegistry",
          "writable": true
        },
        {
          "name": "pool",
          "docs": [
            "The pool to unregister"
          ]
        },
        {
          "name": "admin",
          "docs": [
            "The admin unregistering the pool (must be the pool registry authority)"
          ],
          "signer": true
        }
      ],
      "args": []
    },
    {
      "name": "updateRewardAccrual",
      "docs": [
        "Update reward accrual"
      ],
      "discriminator": [
        42,
        171,
        62,
        105,
        181,
        163,
        184,
        159
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true
        }
      ],
      "args": [],
      "returns": "u64"
    }
  ],
  "accounts": [
    {
      "name": "decentralPool",
      "discriminator": [
        114,
        176,
        195,
        231,
        128,
        189,
        31,
        24
      ]
    },
    {
      "name": "poolRegistry",
      "discriminator": [
        113,
        149,
        124,
        60,
        130,
        240,
        64,
        157
      ]
    },
    {
      "name": "poolTokenMetadata",
      "discriminator": [
        5,
        34,
        196,
        48,
        155,
        113,
        83,
        117
      ]
    },
    {
      "name": "principalWithdrawalRequest",
      "discriminator": [
        19,
        39,
        55,
        16,
        166,
        197,
        103,
        201
      ]
    },
    {
      "name": "roleAssignment",
      "discriminator": [
        205,
        130,
        191,
        231,
        211,
        225,
        155,
        246
      ]
    },
    {
      "name": "yieldWithdrawalRequest",
      "discriminator": [
        242,
        0,
        127,
        182,
        149,
        252,
        169,
        16
      ]
    }
  ],
  "events": [
    {
      "name": "investmentLimitsSetEvent",
      "discriminator": [
        101,
        250,
        91,
        236,
        178,
        80,
        75,
        159
      ]
    }
  ],
  "errors": [
    {
      "code": 6000,
      "name": "poolPaused",
      "msg": "Pool is paused"
    },
    {
      "code": 6001,
      "name": "poolNotPaused",
      "msg": "Pool is not paused"
    },
    {
      "code": 6002,
      "name": "poolAlreadyPaused",
      "msg": "Pool is already paused"
    },
    {
      "code": 6003,
      "name": "poolShutdown",
      "msg": "Pool is shut down"
    },
    {
      "code": 6004,
      "name": "poolAlreadyShutdown",
      "msg": "Pool is already shut down"
    },
    {
      "code": 6005,
      "name": "invalidAmount",
      "msg": "Invalid amount"
    },
    {
      "code": 6006,
      "name": "positionFullyRedeemed",
      "msg": "Position is fully redeemed"
    },
    {
      "code": 6007,
      "name": "belowMinimumInvestmentPeriod",
      "msg": "Below minimum investment period"
    },
    {
      "code": 6008,
      "name": "amountExceedsMaximum",
      "msg": "Amount exceeds maximum"
    },
    {
      "code": 6009,
      "name": "amountBelowMinimum",
      "msg": "Amount below minimum"
    },
    {
      "code": 6010,
      "name": "insufficientLiquidity",
      "msg": "Insufficient liquidity"
    },
    {
      "code": 6011,
      "name": "withdrawalNotApproved",
      "msg": "Withdrawal not approved"
    },
    {
      "code": 6012,
      "name": "withdrawalAlreadyExecuted",
      "msg": "Withdrawal already executed"
    },
    {
      "code": 6013,
      "name": "withdrawalAlreadyApproved",
      "msg": "Withdrawal already approved"
    },
    {
      "code": 6014,
      "name": "noRewardsToWithdraw",
      "msg": "No rewards to withdraw"
    },
    {
      "code": 6015,
      "name": "paymentFrequencyNotMet",
      "msg": "Payment frequency not met"
    },
    {
      "code": 6016,
      "name": "invalidRole",
      "msg": "Invalid role"
    },
    {
      "code": 6017,
      "name": "unauthorized",
      "msg": "unauthorized"
    },
    {
      "code": 6018,
      "name": "arithmeticOverflow",
      "msg": "Arithmetic overflow"
    },
    {
      "code": 6019,
      "name": "invalidPool",
      "msg": "Invalid pool"
    },
    {
      "code": 6020,
      "name": "invalidTokenAccount",
      "msg": "Invalid token account"
    },
    {
      "code": 6021,
      "name": "tokenBelongsToAnotherPool",
      "msg": "Token belongs to another pool"
    },
    {
      "code": 6022,
      "name": "invalidInvestmentAmount",
      "msg": "Invalid investment amount"
    },
    {
      "code": 6023,
      "name": "positionNotFullyRedeemed",
      "msg": "Position is not fully redeemed"
    },
    {
      "code": 6024,
      "name": "batchSizeExceeded",
      "msg": "Batch size exceeded maximum allowed"
    },
    {
      "code": 6025,
      "name": "emptyBatch",
      "msg": "Empty batch not allowed"
    },
    {
      "code": 6026,
      "name": "invalidRemainingAccountsCount",
      "msg": "Invalid remaining accounts count"
    },
    {
      "code": 6027,
      "name": "accountBorrowFailed",
      "msg": "Account borrow failed"
    },
    {
      "code": 6028,
      "name": "accountDeserializationFailed",
      "msg": "Account deserialization failed"
    },
    {
      "code": 6029,
      "name": "accountSerializationFailed",
      "msg": "Account serialization failed"
    },
    {
      "code": 6030,
      "name": "invalidAccountOwner",
      "msg": "Invalid account owner"
    },
    {
      "code": 6031,
      "name": "invalidNftMint",
      "msg": "Invalid NFT mint"
    },
    {
      "code": 6032,
      "name": "invalidMetadataUri",
      "msg": "Invalid metadata URI"
    },
    {
      "code": 6033,
      "name": "minimumInvestmentPeriodNotMet",
      "msg": "Payment frequency period not met"
    },
    {
      "code": 6034,
      "name": "invalidWithdrawalRequest",
      "msg": "Invalid withdrawal request"
    },
    {
      "code": 6035,
      "name": "withdrawalRequestNotApproved",
      "msg": "Withdrawal request not approved"
    }
  ],
  "types": [
    {
      "name": "decentralPool",
      "docs": [
        "Represents an investment pool"
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "factory",
            "docs": [
              "The factory that created this pool (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "authority",
            "docs": [
              "The authority that can manage the pool (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "stablecoinMint",
            "docs": [
              "The mint of the stablecoin used in this pool (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "stablecoinDecimals",
            "docs": [
              "The decimals of the stablecoin (1 byte)"
            ],
            "type": "u8"
          },
          {
            "name": "stablecoinVault",
            "docs": [
              "The token account holding the pool's stablecoin reserves (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "fixedApyBasisPoints",
            "docs": [
              "The fixed APY in basis points (e.g., 1800 for 18%) (16 bytes)"
            ],
            "type": "u128"
          },
          {
            "name": "fixedApyWad",
            "docs": [
              "The fixed APY scaled by WAD (1e18) (16 bytes)"
            ],
            "type": "u128"
          },
          {
            "name": "fixedDailyRateWad",
            "docs": [
              "The daily interest rate scaled by WAD (16 bytes)"
            ],
            "type": "u128"
          },
          {
            "name": "paymentFrequencySeconds",
            "docs": [
              "Payment frequency in seconds (8 bytes)"
            ],
            "type": "u64"
          },
          {
            "name": "minimumInvestmentPeriodSeconds",
            "docs": [
              "Minimum investment period in seconds (8 bytes)"
            ],
            "type": "u64"
          },
          {
            "name": "principalWithdrawalDelaySeconds",
            "docs": [
              "Principal withdrawal delay in seconds (8 bytes)"
            ],
            "type": "u64"
          },
          {
            "name": "minimumInvestmentAmount",
            "docs": [
              "Minimum investment amount in stablecoin base units (8 bytes)"
            ],
            "type": "u64"
          },
          {
            "name": "maximumInvestmentAmount",
            "docs": [
              "Maximum investment amount in stablecoin base units (8 bytes)"
            ],
            "type": "u64"
          },
          {
            "name": "totalPrincipalShares",
            "docs": [
              "Total principal shares currently in the pool (8 bytes)"
            ],
            "type": "u64"
          },
          {
            "name": "cumulativeRewardPerShare",
            "docs": [
              "Cumulative reward per share (scaled by REWARD_PRECISION) (16 bytes)"
            ],
            "type": "u128"
          },
          {
            "name": "lastUpdateTime",
            "docs": [
              "Last update timestamp for reward calculations (8 bytes)"
            ],
            "type": "i64"
          },
          {
            "name": "isPaused",
            "docs": [
              "Whether the pool is paused (1 byte)"
            ],
            "type": "bool"
          },
          {
            "name": "isShutdown",
            "docs": [
              "Whether the pool is shutdown (1 byte)"
            ],
            "type": "bool"
          },
          {
            "name": "totalDeposits",
            "docs": [
              "The total amount of stablecoins deposited in the pool (8 bytes)"
            ],
            "type": "u64"
          },
          {
            "name": "totalPositions",
            "docs": [
              "The total number of LP positions created (8 bytes)"
            ],
            "type": "u64"
          },
          {
            "name": "collection",
            "docs": [
              "The NFT collection address for LP positions (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "collectionAuthority",
            "docs": [
              "The NFT collection authority (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "bump",
            "docs": [
              "Bump seed for PDA derivation (1 byte)"
            ],
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "investmentLimitsSetEvent",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "type": "pubkey"
          },
          {
            "name": "minimumInvestmentAmount",
            "type": "u64"
          },
          {
            "name": "maximumInvestmentAmount",
            "type": "u64"
          }
        ]
      }
    },
    {
      "name": "lpPositionInfo",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "type": "pubkey"
          },
          {
            "name": "mint",
            "type": "pubkey"
          },
          {
            "name": "tokenAccount",
            "type": "pubkey"
          },
          {
            "name": "owner",
            "type": "pubkey"
          },
          {
            "name": "principalAmount",
            "type": "u64"
          },
          {
            "name": "principalRedeemed",
            "type": "u64"
          },
          {
            "name": "rewardDebt",
            "type": "u64"
          },
          {
            "name": "createdAt",
            "type": "i64"
          },
          {
            "name": "lastYieldPayoutTime",
            "type": "i64"
          },
          {
            "name": "positionNumber",
            "type": "u64"
          },
          {
            "name": "metadataUri",
            "type": "string"
          }
        ]
      }
    },
    {
      "name": "poolRegistry",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "authority",
            "type": "pubkey"
          },
          {
            "name": "bump",
            "type": "u8"
          },
          {
            "name": "pools",
            "type": {
              "vec": "pubkey"
            }
          },
          {
            "name": "poolTokenMint",
            "type": "pubkey"
          },
          {
            "name": "poolTokenCollection",
            "type": "pubkey"
          },
          {
            "name": "poolImplementation",
            "type": "pubkey"
          }
        ]
      }
    },
    {
      "name": "poolTokenMetadata",
      "docs": [
        "Represents the metadata for an LP NFT"
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "docs": [
              "The pool this NFT belongs to (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "mint",
            "docs": [
              "The mint of the NFT (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "metadata",
            "docs": [
              "The metadata PDA for this NFT (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "masterEdition",
            "docs": [
              "The master edition PDA for this NFT (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "tokenAccount",
            "docs": [
              "The token account holding the NFT (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "owner",
            "docs": [
              "The owner of the NFT (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "principalAmount",
            "docs": [
              "Initial principal amount deposited (8 bytes)"
            ],
            "type": "u64"
          },
          {
            "name": "principalRedeemed",
            "docs": [
              "Principal amount already withdrawn (8 bytes)"
            ],
            "type": "u64"
          },
          {
            "name": "rewardDebt",
            "docs": [
              "Accumulated rewards already accounted for (scaled by REWARD_PRECISION) (16 bytes)"
            ],
            "type": "u128"
          },
          {
            "name": "createdAt",
            "docs": [
              "Timestamp when the position was created (8 bytes)"
            ],
            "type": "i64"
          },
          {
            "name": "lastYieldPayoutTime",
            "docs": [
              "Timestamp of last yield payout (8 bytes)"
            ],
            "type": "i64"
          },
          {
            "name": "bump",
            "docs": [
              "Bump seed for PDA derivation (1 byte)"
            ],
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "principalWithdrawalRequest",
      "docs": [
        "Request for withdrawing principal from a pool"
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "docs": [
              "The pool this request belongs to (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "nftMint",
            "docs": [
              "The NFT mint for the LP position (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "owner",
            "docs": [
              "The owner of the LP position (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "amount",
            "docs": [
              "The amount of principal to withdraw (8 bytes)"
            ],
            "type": "u64"
          },
          {
            "name": "createdAt",
            "docs": [
              "The timestamp when this request was created (8 bytes)"
            ],
            "type": "i64"
          },
          {
            "name": "isApproved",
            "docs": [
              "Whether this request has been approved (1 byte)"
            ],
            "type": "bool"
          },
          {
            "name": "isExecuted",
            "docs": [
              "Whether this request has been executed (1 byte)"
            ],
            "type": "bool"
          },
          {
            "name": "bump",
            "docs": [
              "Bump seed for PDA derivation (1 byte)"
            ],
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "role",
      "docs": [
        "Represents the roles in the protocol"
      ],
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "admin"
          },
          {
            "name": "approver"
          },
          {
            "name": "liquidityProvider"
          },
          {
            "name": "borrower"
          },
          {
            "name": "upgrader"
          },
          {
            "name": "poolCreator"
          },
          {
            "name": "poolOperator"
          },
          {
            "name": "nftBurner"
          }
        ]
      }
    },
    {
      "name": "roleAssignment",
      "docs": [
        "Individual role assignment account - allows multiple addresses per role"
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "docs": [
              "The pool this role assignment belongs to (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "role",
            "docs": [
              "The role being assigned (1 byte + padding)"
            ],
            "type": {
              "defined": {
                "name": "role"
              }
            }
          },
          {
            "name": "assignee",
            "docs": [
              "The address that has this role (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "assignedAt",
            "docs": [
              "When this role was assigned (8 bytes)"
            ],
            "type": "i64"
          },
          {
            "name": "assignedBy",
            "docs": [
              "Who assigned this role (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "bump",
            "docs": [
              "Bump seed for PDA derivation (1 byte)"
            ],
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "yieldWithdrawalRequest",
      "docs": [
        "Request for withdrawing yield from a pool"
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "docs": [
              "The pool this request belongs to (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "nftMint",
            "docs": [
              "The NFT mint for the LP position (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "owner",
            "docs": [
              "The owner of the LP position (32 bytes)"
            ],
            "type": "pubkey"
          },
          {
            "name": "amount",
            "docs": [
              "The amount of yield to withdraw (8 bytes)"
            ],
            "type": "u64"
          },
          {
            "name": "createdAt",
            "docs": [
              "The timestamp when this request was created (8 bytes)"
            ],
            "type": "i64"
          },
          {
            "name": "isApproved",
            "docs": [
              "Whether this request has been approved (1 byte)"
            ],
            "type": "bool"
          },
          {
            "name": "isExecuted",
            "docs": [
              "Whether this request has been executed (1 byte)"
            ],
            "type": "bool"
          },
          {
            "name": "bump",
            "docs": [
              "Bump seed for PDA derivation (1 byte)"
            ],
            "type": "u8"
          }
        ]
      }
    }
  ]
};
