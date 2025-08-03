# Guia de Integração - Decentral Pool Solana

## 📋 Pré-requisitos

```bash
npm install @coral-xyz/anchor @solana/web3.js @solana/spl-token
```

## 🏗️ Estrutura de Integração

### 1. Configuração do Cliente Anchor

```typescript
// lib/anchor-client.ts
import { AnchorProvider, Program, web3 } from '@coral-xyz/anchor';
import { Connection, PublicKey, Keypair } from '@solana/web3.js';
import { IDL } from '../target/types/decentral_pool';

export class DecentralPoolClient {
  private program: Program;
  private connection: Connection;
  private provider: AnchorProvider;

  constructor(
    connection: Connection,
    wallet: any, // Phantom, Solflare, etc.
    programId: string = "k1mukvZJ6T38wPw7Ti7AKko4BQ8GR5PyUNufKFUPWTx"
  ) {
    this.connection = connection;
    this.provider = new AnchorProvider(
      connection,
      wallet,
      { commitment: 'confirmed' }
    );
    
    this.program = new Program(IDL, programId, this.provider);
  }

  // Métodos principais
  async deposit(poolAddress: string, amount: number) {
    // Implementação do depósito
  }

  async requestYieldWithdrawal(poolAddress: string, nftMint: string) {
    // Implementação do saque de yield
  }

  async getPoolInfo(poolAddress: string) {
    // Buscar informações do pool
  }
}
```

### 2. Hooks React para Integração

```typescript
// hooks/useDecentralPool.ts
import { useState, useEffect } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { DecentralPoolClient } from '../lib/anchor-client';

export const useDecentralPool = () => {
  const { connection } = useConnection();
  const wallet = useWallet();
  const [client, setClient] = useState<DecentralPoolClient | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (wallet.publicKey && connection) {
      setClient(new DecentralPoolClient(connection, wallet));
    }
  }, [wallet.publicKey, connection]);

  const deposit = async (poolAddress: string, amount: number) => {
    if (!client) return;
    
    setLoading(true);
    setError(null);
    
    try {
      const result = await client.deposit(poolAddress, amount);
      return result;
    } catch (err) {
      setError(err.message);
      throw err;
    } finally {
      setLoading(false);
    }
  };

  const requestYieldWithdrawal = async (poolAddress: string, nftMint: string) => {
    if (!client) return;
    
    setLoading(true);
    setError(null);
    
    try {
      const result = await client.requestYieldWithdrawal(poolAddress, nftMint);
      return result;
    } catch (err) {
      setError(err.message);
      throw err;
    } finally {
      setLoading(false);
    }
  };

  return {
    client,
    loading,
    error,
    deposit,
    requestYieldWithdrawal,
  };
};
```

### 3. Componentes React Prontos

```typescript
// components/DepositForm.tsx
import React, { useState } from 'react';
import { useDecentralPool } from '../hooks/useDecentralPool';

interface DepositFormProps {
  poolAddress: string;
  onSuccess?: () => void;
}

export const DepositForm: React.FC<DepositFormProps> = ({ 
  poolAddress, 
  onSuccess 
}) => {
  const [amount, setAmount] = useState('');
  const { deposit, loading, error } = useDecentralPool();

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    
    try {
      await deposit(poolAddress, parseFloat(amount));
      setAmount('');
      onSuccess?.();
    } catch (err) {
      console.error('Erro no depósito:', err);
    }
  };

  return (
    <form onSubmit={handleSubmit} className="space-y-4">
      <div>
        <label className="block text-sm font-medium text-gray-700">
          Valor para Depositar (USDC)
        </label>
        <input
          type="number"
          value={amount}
          onChange={(e) => setAmount(e.target.value)}
          className="mt-1 block w-full rounded-md border-gray-300 shadow-sm"
          placeholder="0.00"
          step="0.01"
          min="0"
          required
        />
      </div>

      {error && (
        <div className="text-red-600 text-sm">{error}</div>
      )}

      <button
        type="submit"
        disabled={loading || !amount}
        className="w-full bg-blue-600 text-white py-2 px-4 rounded-md hover:bg-blue-700 disabled:opacity-50"
      >
        {loading ? 'Processando...' : 'Depositar'}
      </button>
    </form>
  );
};
```

```typescript
// components/PoolInfo.tsx
import React, { useEffect, useState } from 'react';
import { useDecentralPool } from '../hooks/useDecentralPool';

interface PoolInfoProps {
  poolAddress: string;
}

export const PoolInfo: React.FC<PoolInfoProps> = ({ poolAddress }) => {
  const { client } = useDecentralPool();
  const [poolData, setPoolData] = useState<any>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const fetchPoolInfo = async () => {
      if (!client) return;
      
      try {
        const info = await client.getPoolInfo(poolAddress);
        setPoolData(info);
      } catch (err) {
        console.error('Erro ao buscar dados do pool:', err);
      } finally {
        setLoading(false);
      }
    };

    fetchPoolInfo();
  }, [client, poolAddress]);

  if (loading) {
    return <div>Carregando informações do pool...</div>;
  }

  if (!poolData) {
    return <div>Erro ao carregar dados do pool</div>;
  }

  return (
    <div className="bg-white p-6 rounded-lg shadow">
      <h3 className="text-lg font-semibold mb-4">Informações do Pool</h3>
      
      <div className="space-y-2">
        <div className="flex justify-between">
          <span>APY Fixo:</span>
          <span className="font-medium">
            {(poolData.fixedApyBasisPoints / 100).toFixed(2)}%
          </span>
        </div>
        
        <div className="flex justify-between">
          <span>Total Depositado:</span>
          <span className="font-medium">
            {poolData.totalDeposits.toLocaleString()} USDC
          </span>
        </div>
        
        <div className="flex justify-between">
          <span>Posições Criadas:</span>
          <span className="font-medium">
            {poolData.totalPositions}
          </span>
        </div>
        
        <div className="flex justify-between">
          <span>Status:</span>
          <span className={`font-medium ${
            poolData.isPaused ? 'text-red-600' : 'text-green-600'
          }`}>
            {poolData.isPaused ? 'Pausado' : 'Ativo'}
          </span>
        </div>
      </div>
    </div>
  );
};
```

### 4. Implementação dos Métodos do Cliente

```typescript
// lib/anchor-client.ts (continuação)

export class DecentralPoolClient {
  // ... código anterior ...

  async deposit(poolAddress: string, amount: number) {
    const pool = new PublicKey(poolAddress);
    
    // Gerar novo keypair para o NFT
    const nftMint = Keypair.generate();
    
    // Calcular PDAs
    const [nftMetadata] = PublicKey.findProgramAddressSync(
      [
        Buffer.from('lp_nft'),
        pool.toBuffer(),
        nftMint.publicKey.toBuffer(),
      ],
      this.program.programId
    );

    const [liquidityProviderTokenAta] = PublicKey.findProgramAddressSync(
      [
        this.provider.wallet.publicKey.toBuffer(),
        new PublicKey('ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL').toBuffer(),
        nftMint.publicKey.toBuffer(),
      ],
      new PublicKey('ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL')
    );

    // Buscar conta USDC do usuário
    const liquidityProviderUsdcAta = await this.getAssociatedTokenAddress(
      new PublicKey('EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v'), // USDC mint
      this.provider.wallet.publicKey
    );

    // Buscar vault do pool
    const poolAccount = await this.program.account.decentralPool.fetch(pool);
    const poolVault = poolAccount.stablecoinVault;

    const tx = await this.program.methods
      .deposit(new BN(amount * 1e6)) // Converter para base units (6 decimais)
      .accounts({
        pool,
        nftMint: nftMint.publicKey,
        nftMetadata,
        liquidityProviderTokenAta,
        liquidityProviderUsdcAta,
        poolVault,
        usdcMint: new PublicKey('EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v'),
        liquidityProvider: this.provider.wallet.publicKey,
        systemProgram: web3.SystemProgram.programId,
        tokenProgram: web3.TokenProgram.programId,
        associatedTokenProgram: web3.AssociatedTokenProgram.programId,
        rent: web3.SYSVAR_RENT_PUBKEY,
        metadata: this.getMetadataAddress(nftMint.publicKey),
        masterEdition: this.getMasterEditionAddress(nftMint.publicKey),
        metadataProgram: new PublicKey('metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s'),
      })
      .signers([nftMint])
      .rpc();

    return { tx, nftMint: nftMint.publicKey.toString() };
  }

  async requestYieldWithdrawal(poolAddress: string, nftMint: string) {
    const pool = new PublicKey(poolAddress);
    const nftMintPubkey = new PublicKey(nftMint);
    
    const [nftMetadata] = PublicKey.findProgramAddressSync(
      [
        Buffer.from('lp_nft'),
        pool.toBuffer(),
        nftMintPubkey.toBuffer(),
      ],
      this.program.programId
    );

    const [withdrawalRequest] = PublicKey.findProgramAddressSync(
      [
        Buffer.from('yield_withdrawal'),
        pool.toBuffer(),
        nftMintPubkey.toBuffer(),
      ],
      this.program.programId
    );

    const tx = await this.program.methods
      .requestYieldWithdrawal()
      .accounts({
        pool,
        nftMint: nftMintPubkey,
        nftMetadata,
        withdrawalRequest,
        liquidityProvider: this.provider.wallet.publicKey,
        systemProgram: web3.SystemProgram.programId,
        rent: web3.SYSVAR_RENT_PUBKEY,
      })
      .rpc();

    return { tx, withdrawalRequest: withdrawalRequest.toString() };
  }

  async getPoolInfo(poolAddress: string) {
    const pool = new PublicKey(poolAddress);
    return await this.program.account.decentralPool.fetch(pool);
  }

  // Métodos auxiliares
  private async getAssociatedTokenAddress(mint: PublicKey, owner: PublicKey) {
    return await web3.AssociatedTokenProgram.associatedTokenAddress(
      owner,
      mint
    );
  }

  private getMetadataAddress(mint: PublicKey) {
    const [metadata] = PublicKey.findProgramAddressSync(
      [
        Buffer.from('metadata'),
        new PublicKey('metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s').toBuffer(),
        mint.toBuffer(),
      ],
      new PublicKey('metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s')
    );
    return metadata;
  }

  private getMasterEditionAddress(mint: PublicKey) {
    const [masterEdition] = PublicKey.findProgramAddressSync(
      [
        Buffer.from('metadata'),
        new PublicKey('metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s').toBuffer(),
        mint.toBuffer(),
        Buffer.from('edition'),
      ],
      new PublicKey('metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s')
    );
    return masterEdition;
  }
}
```

### 5. Configuração do Wallet Provider

```typescript
// App.tsx ou _app.tsx
import { WalletAdapterNetwork } from '@solana/wallet-adapter-base';
import { ConnectionProvider, WalletProvider } from '@solana/wallet-adapter-react';
import { WalletModalProvider } from '@solana/wallet-adapter-react-ui';
import { PhantomWalletAdapter } from '@solana/wallet-adapter-wallets';
import { clusterApiUrl } from '@solana/web3.js';
import { useMemo } from 'react';

require('@solana/wallet-adapter-react-ui/styles.css');

export default function App({ Component, pageProps }) {
  const network = WalletAdapterNetwork.Devnet;
  const endpoint = useMemo(() => clusterApiUrl(network), [network]);
  const wallets = useMemo(() => [new PhantomWalletAdapter()], []);

  return (
    <ConnectionProvider endpoint={endpoint}>
      <WalletProvider wallets={wallets} autoConnect>
        <WalletModalProvider>
          <Component {...pageProps} />
        </WalletModalProvider>
      </WalletProvider>
    </ConnectionProvider>
  );
}
```

### 6. Exemplo de Uso no Componente Principal

```typescript
// pages/index.tsx ou componente principal
import React from 'react';
import { useWallet } from '@solana/wallet-adapter-react';
import { WalletMultiButton } from '@solana/wallet-adapter-react-ui';
import { DepositForm } from '../components/DepositForm';
import { PoolInfo } from '../components/PoolInfo';

export default function Home() {
  const { publicKey } = useWallet();
  const poolAddress = "SEU_POOL_ADDRESS_AQUI"; // Endereço do pool deployado

  return (
    <div className="min-h-screen bg-gray-50">
      <div className="max-w-4xl mx-auto py-8 px-4">
        <div className="flex justify-between items-center mb-8">
          <h1 className="text-3xl font-bold text-gray-900">
            Decentral Pool
          </h1>
          <WalletMultiButton />
        </div>

        {publicKey ? (
          <div className="grid grid-cols-1 md:grid-cols-2 gap-8">
            <div>
              <h2 className="text-xl font-semibold mb-4">Informações do Pool</h2>
              <PoolInfo poolAddress={poolAddress} />
            </div>
            
            <div>
              <h2 className="text-xl font-semibold mb-4">Fazer Depósito</h2>
              <DepositForm 
                poolAddress={poolAddress}
                onSuccess={() => {
                  // Atualizar dados ou mostrar notificação
                  console.log('Depósito realizado com sucesso!');
                }}
              />
            </div>
          </div>
        ) : (
          <div className="text-center py-12">
            <p className="text-gray-600 mb-4">
              Conecte sua carteira para começar
            </p>
          </div>
        )}
      </div>
    </div>
  );
}
```

## 🔧 Configurações Adicionais

### 1. Variáveis de Ambiente

```env
# .env.local
NEXT_PUBLIC_PROGRAM_ID=k1mukvZJ6T38wPw7Ti7AKko4BQ8GR5PyUNufKFUPWTx
NEXT_PUBLIC_USDC_MINT=EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v
NEXT_PUBLIC_POOL_ADDRESS=SEU_POOL_ADDRESS_AQUI
```

### 2. Tipos TypeScript

```typescript
// types/decentral-pool.ts
export interface PoolData {
  factory: string;
  authority: string;
  stablecoinMint: string;
  stablecoinDecimals: number;
  stablecoinVault: string;
  fixedApyBasisPoints: number;
  fixedApyWad: number;
  fixedDailyRateWad: number;
  paymentFrequencySeconds: number;
  minimumInvestmentPeriodSeconds: number;
  principalWithdrawalDelaySeconds: number;
  minimumInvestmentAmount: number;
  maximumInvestmentAmount: number;
  totalPrincipalShares: number;
  cumulativeRewardPerShare: number;
  lastUpdateTime: number;
  isPaused: boolean;
  isShutdown: boolean;
  totalDeposits: number;
  totalPositions: number;
  collection: string;
  collectionAuthority: string;
  bump: number;
}

export interface NftMetadata {
  pool: string;
  mint: string;
  metadata: string;
  masterEdition: string;
  tokenAccount: string;
  owner: string;
  principalAmount: number;
  principalRedeemed: number;
  rewardDebt: number;
  createdAt: number;
  lastYieldPayoutTime: number;
  bump: number;
}
```

## 🚀 Próximos Passos

1. **Deploy do Contrato**: Deploy o programa na rede desejada
2. **Configuração do Pool**: Inicializar um pool com os parâmetros desejados
3. **Configuração de Roles**: Atribuir roles necessários
4. **Testes**: Testar todas as funcionalidades
5. **UI/UX**: Adaptar a interface ao seu design

## 📝 Notas Importantes

- **Rede**: Configure para devnet/testnet durante desenvolvimento
- **Tokens**: Use USDC devnet para testes
- **Gas**: Configure limites adequados para transações
- **Erros**: Implemente tratamento robusto de erros
- **Loading States**: Adicione estados de carregamento adequados

Este guia fornece uma base sólida para integrar o contrato Decentral Pool no seu aplicativo. Adapte conforme necessário para seu caso de uso específico! 