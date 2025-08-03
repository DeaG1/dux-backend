# Exemplo Prático: Adaptando Frontend Mockado para Contrato Real

## 🔄 Transformação de Mock para Real

### Antes (Mockado)
```typescript
// hooks/usePoolMock.ts
export const usePoolMock = () => {
  const [poolData, setPoolData] = useState({
    apy: 18.5,
    totalDeposits: 1000000,
    totalPositions: 150,
    isActive: true
  });

  const deposit = async (amount: number) => {
    // Simular delay
    await new Promise(resolve => setTimeout(resolve, 2000));
    
    // Atualizar dados mockados
    setPoolData(prev => ({
      ...prev,
      totalDeposits: prev.totalDeposits + amount,
      totalPositions: prev.totalPositions + 1
    }));
    
    return { success: true, txHash: 'mock-tx-hash' };
  };

  return { poolData, deposit };
};
```

### Depois (Contrato Real)
```typescript
// hooks/usePoolReal.ts
import { useDecentralPool } from './useDecentralPool';

export const usePoolReal = (poolAddress: string) => {
  const { client, loading, error } = useDecentralPool();
  const [poolData, setPoolData] = useState(null);

  useEffect(() => {
    const fetchPoolData = async () => {
      if (!client) return;
      
      try {
        const data = await client.getPoolInfo(poolAddress);
        setPoolData({
          apy: (data.fixedApyBasisPoints / 100),
          totalDeposits: data.totalDeposits / 1e6, // Converter de base units
          totalPositions: data.totalPositions,
          isActive: !data.isPaused && !data.isShutdown
        });
      } catch (err) {
        console.error('Erro ao buscar dados do pool:', err);
      }
    };

    fetchPoolData();
  }, [client, poolAddress]);

  const deposit = async (amount: number) => {
    if (!client) throw new Error('Cliente não inicializado');
    
    try {
      const result = await client.deposit(poolAddress, amount);
      
      // Atualizar dados locais
      setPoolData(prev => ({
        ...prev,
        totalDeposits: prev.totalDeposits + amount,
        totalPositions: prev.totalPositions + 1
      }));
      
      return { success: true, txHash: result.tx, nftMint: result.nftMint };
    } catch (err) {
      throw new Error(`Erro no depósito: ${err.message}`);
    }
  };

  return { 
    poolData, 
    deposit, 
    loading, 
    error 
  };
};
```

## 🎯 Adaptação de Componentes

### Componente de Depósito

```typescript
// components/DepositCard.tsx
import React, { useState } from 'react';
import { usePoolReal } from '../hooks/usePoolReal';

interface DepositCardProps {
  poolAddress: string;
}

export const DepositCard: React.FC<DepositCardProps> = ({ poolAddress }) => {
  const [amount, setAmount] = useState('');
  const [isProcessing, setIsProcessing] = useState(false);
  const { deposit, loading, error } = usePoolReal(poolAddress);

  const handleDeposit = async (e: React.FormEvent) => {
    e.preventDefault();
    setIsProcessing(true);

    try {
      const result = await deposit(parseFloat(amount));
      
      // Mostrar notificação de sucesso
      toast.success(`Depósito realizado! NFT: ${result.nftMint}`);
      
      // Limpar formulário
      setAmount('');
      
    } catch (err) {
      toast.error(`Erro: ${err.message}`);
    } finally {
      setIsProcessing(false);
    }
  };

  return (
    <div className="bg-white rounded-lg shadow-md p-6">
      <h3 className="text-lg font-semibold mb-4">Fazer Depósito</h3>
      
      <form onSubmit={handleDeposit}>
        <div className="mb-4">
          <label className="block text-sm font-medium text-gray-700 mb-2">
            Valor (USDC)
          </label>
          <input
            type="number"
            value={amount}
            onChange={(e) => setAmount(e.target.value)}
            className="w-full px-3 py-2 border border-gray-300 rounded-md"
            placeholder="0.00"
            step="0.01"
            min="0"
            required
            disabled={loading || isProcessing}
          />
        </div>

        {error && (
          <div className="mb-4 text-red-600 text-sm">{error}</div>
        )}

        <button
          type="submit"
          disabled={loading || isProcessing || !amount}
          className="w-full bg-blue-600 text-white py-2 px-4 rounded-md hover:bg-blue-700 disabled:opacity-50"
        >
          {isProcessing ? 'Processando...' : 'Depositar'}
        </button>
      </form>
    </div>
  );
};
```

### Componente de Informações do Pool

```typescript
// components/PoolStats.tsx
import React from 'react';
import { usePoolReal } from '../hooks/usePoolReal';

interface PoolStatsProps {
  poolAddress: string;
}

export const PoolStats: React.FC<PoolStatsProps> = ({ poolAddress }) => {
  const { poolData, loading } = usePoolReal(poolAddress);

  if (loading) {
    return (
      <div className="bg-white rounded-lg shadow-md p-6">
        <div className="animate-pulse">
          <div className="h-4 bg-gray-200 rounded w-1/4 mb-4"></div>
          <div className="space-y-2">
            <div className="h-3 bg-gray-200 rounded"></div>
            <div className="h-3 bg-gray-200 rounded w-3/4"></div>
            <div className="h-3 bg-gray-200 rounded w-1/2"></div>
          </div>
        </div>
      </div>
    );
  }

  if (!poolData) {
    return (
      <div className="bg-white rounded-lg shadow-md p-6">
        <p className="text-gray-500">Erro ao carregar dados do pool</p>
      </div>
    );
  }

  return (
    <div className="bg-white rounded-lg shadow-md p-6">
      <h3 className="text-lg font-semibold mb-4">Estatísticas do Pool</h3>
      
      <div className="grid grid-cols-2 gap-4">
        <div className="text-center">
          <div className="text-2xl font-bold text-blue-600">
            {poolData.apy.toFixed(2)}%
          </div>
          <div className="text-sm text-gray-600">APY Fixo</div>
        </div>
        
        <div className="text-center">
          <div className="text-2xl font-bold text-green-600">
            ${poolData.totalDeposits.toLocaleString()}
          </div>
          <div className="text-sm text-gray-600">Total Depositado</div>
        </div>
        
        <div className="text-center">
          <div className="text-2xl font-bold text-purple-600">
            {poolData.totalPositions}
          </div>
          <div className="text-sm text-gray-600">Posições</div>
        </div>
        
        <div className="text-center">
          <div className={`text-2xl font-bold ${
            poolData.isActive ? 'text-green-600' : 'text-red-600'
          }`}>
            {poolData.isActive ? 'Ativo' : 'Inativo'}
          </div>
          <div className="text-sm text-gray-600">Status</div>
        </div>
      </div>
    </div>
  );
};
```

## 🔧 Configuração de Ambiente

### 1. Arquivo de Configuração

```typescript
// config/constants.ts
export const CONFIG = {
  // Rede
  NETWORK: process.env.NEXT_PUBLIC_NETWORK || 'devnet',
  
  // Programas
  PROGRAM_ID: process.env.NEXT_PUBLIC_PROGRAM_ID || 'k1mukvZJ6T38wPw7Ti7AKko4BQ8GR5PyUNufKFUPWTx',
  
  // Tokens
  USDC_MINT: process.env.NEXT_PUBLIC_USDC_MINT || 'EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v',
  
  // Pools (configurar após deploy)
  POOLS: {
    MAIN: process.env.NEXT_PUBLIC_MAIN_POOL_ADDRESS,
    TEST: process.env.NEXT_PUBLIC_TEST_POOL_ADDRESS,
  },
  
  // Configurações de UI
  UI: {
    DECIMALS: 6,
    MIN_DEPOSIT: 10, // USDC
    MAX_DEPOSIT: 1000000, // USDC
  }
};
```

### 2. Provider de Contexto

```typescript
// contexts/PoolContext.tsx
import React, { createContext, useContext, useState } from 'react';
import { usePoolReal } from '../hooks/usePoolReal';

interface PoolContextType {
  selectedPool: string;
  setSelectedPool: (address: string) => void;
  poolData: any;
  loading: boolean;
  error: string | null;
  deposit: (amount: number) => Promise<any>;
}

const PoolContext = createContext<PoolContextType | undefined>(undefined);

export const PoolProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const [selectedPool, setSelectedPool] = useState(process.env.NEXT_PUBLIC_MAIN_POOL_ADDRESS || '');
  
  const { poolData, deposit, loading, error } = usePoolReal(selectedPool);

  return (
    <PoolContext.Provider value={{
      selectedPool,
      setSelectedPool,
      poolData,
      loading,
      error,
      deposit
    }}>
      {children}
    </PoolContext.Provider>
  );
};

export const usePool = () => {
  const context = useContext(PoolContext);
  if (!context) {
    throw new Error('usePool deve ser usado dentro de PoolProvider');
  }
  return context;
};
```

## 🎨 Adaptação de UI/UX

### 1. Estados de Loading

```typescript
// components/LoadingStates.tsx
export const LoadingSpinner: React.FC = () => (
  <div className="flex justify-center items-center">
    <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
  </div>
);

export const SkeletonCard: React.FC = () => (
  <div className="bg-white rounded-lg shadow-md p-6">
    <div className="animate-pulse">
      <div className="h-6 bg-gray-200 rounded w-1/3 mb-4"></div>
      <div className="space-y-3">
        <div className="h-4 bg-gray-200 rounded"></div>
        <div className="h-4 bg-gray-200 rounded w-2/3"></div>
        <div className="h-4 bg-gray-200 rounded w-1/2"></div>
      </div>
    </div>
  </div>
);
```

### 2. Notificações

```typescript
// utils/notifications.ts
import { toast } from 'react-hot-toast';

export const showSuccess = (message: string) => {
  toast.success(message, {
    duration: 4000,
    position: 'top-right',
  });
};

export const showError = (message: string) => {
  toast.error(message, {
    duration: 6000,
    position: 'top-right',
  });
};

export const showTransactionSuccess = (txHash: string) => {
  showSuccess(`Transação confirmada! Hash: ${txHash.slice(0, 8)}...`);
};

export const showTransactionError = (error: string) => {
  showError(`Erro na transação: ${error}`);
};
```

## 🚀 Exemplo de Página Completa

```typescript
// pages/pool.tsx
import React from 'react';
import { useWallet } from '@solana/wallet-adapter-react';
import { WalletMultiButton } from '@solana/wallet-adapter-react-ui';
import { PoolProvider, usePool } from '../contexts/PoolContext';
import { DepositCard } from '../components/DepositCard';
import { PoolStats } from '../components/PoolStats';
import { LoadingSpinner } from '../components/LoadingStates';

const PoolPageContent: React.FC = () => {
  const { publicKey } = useWallet();
  const { poolData, loading, error } = usePool();

  if (!publicKey) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">
            Conecte sua Carteira
          </h1>
          <p className="text-gray-600 mb-6">
            Para acessar o pool, conecte sua carteira Solana
          </p>
          <WalletMultiButton />
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gray-50">
      <div className="max-w-6xl mx-auto py-8 px-4">
        {/* Header */}
        <div className="flex justify-between items-center mb-8">
          <div>
            <h1 className="text-3xl font-bold text-gray-900">
              Decentral Pool
            </h1>
            <p className="text-gray-600 mt-2">
              Investimento com retorno fixo em Solana
            </p>
          </div>
          <WalletMultiButton />
        </div>

        {/* Content */}
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-8">
          {/* Pool Stats */}
          <div className="lg:col-span-2">
            <PoolStats />
          </div>

          {/* Deposit Form */}
          <div>
            <DepositCard />
          </div>
        </div>

        {/* Error Display */}
        {error && (
          <div className="mt-6 bg-red-50 border border-red-200 rounded-md p-4">
            <div className="flex">
              <div className="flex-shrink-0">
                <svg className="h-5 w-5 text-red-400" viewBox="0 0 20 20" fill="currentColor">
                  <path fillRule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z" clipRule="evenodd" />
                </svg>
              </div>
              <div className="ml-3">
                <h3 className="text-sm font-medium text-red-800">
                  Erro ao carregar dados
                </h3>
                <div className="mt-2 text-sm text-red-700">
                  {error}
                </div>
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};

const PoolPage: React.FC = () => {
  return (
    <PoolProvider>
      <PoolPageContent />
    </PoolProvider>
  );
};

export default PoolPage;
```

## 📋 Checklist de Migração

- [ ] **Configurar dependências**: Instalar Anchor e Solana SDKs
- [ ] **Configurar wallet provider**: Adicionar suporte a carteiras Solana
- [ ] **Criar cliente Anchor**: Implementar classe de cliente
- [ ] **Adaptar hooks**: Converter hooks mockados para reais
- [ ] **Atualizar componentes**: Modificar componentes para usar dados reais
- [ ] **Adicionar loading states**: Implementar estados de carregamento
- [ ] **Tratamento de erros**: Adicionar tratamento robusto de erros
- [ ] **Notificações**: Implementar sistema de notificações
- [ ] **Testes**: Testar todas as funcionalidades
- [ ] **Deploy**: Fazer deploy do contrato
- [ ] **Configurar pool**: Inicializar pool com parâmetros desejados

Este exemplo mostra como transformar um frontend mockado em uma aplicação real conectada ao contrato Solana! 