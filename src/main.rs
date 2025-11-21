// main.rs
use sha2::{Digest, Sha256};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

const COINS: u64 = 100_000_000;           // 1 coin = 100_000_000 satoshis
const TOTAL_SUPPLY: u64 = 21_000_000 * COINS;
const INITIAL_REWARD: u64 = 50 * COINS;
const HALVING_INTERVAL: u64 = 210_000;
const DIFFICULTY_PREFIX: &str = "0000";    // 4 zeros → ~0.1s por bloco na maioria dos PCs

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Transaction {
    from: String,
    to: String,
    amount: u64, // em satoshis
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Block {
    index: u64,
    timestamp: u64,
    prev_hash: String,
    hash: String,
    nonce: u64,
    transactions: Vec<Transaction>,
    reward: u64,
}

struct Blockchain {
    chain: Vec<Block>,
    current_reward: u64,
}

impl Blockchain {
    fn new() -> Self {
        let mut bc = Blockchain {
            chain: vec![],
            current_reward: INITIAL_REWARD,
        };
        bc.create_genesis();
        bc
    }

    fn create_genesis(&mut self) {
        let genesis = Block {
            index: 0,
            timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
            prev_hash: "0".repeat(64),
            hash: "".to_string(),
            nonce: 0,
            transactions: vec![Transaction {
                from: "system".to_string(),
                to: "satoshi".to_string(),
                amount: INITIAL_REWARD,
            }],
            reward: INITIAL_REWARD,
        };
        let mut mined = genesis;
        Self::mine_block(&mut mined);
        self.chain.push(mined);
        println!("Genesis criado e minerado!");
    }

    fn calculate_hash(block: &Block) -> String {
        let mut hasher = Sha256::new();
        hasher.update(block.index.to_be_bytes());
        hasher.update(block.timestamp.to_be_bytes());
        hasher.update(&block.prev_hash);
        hasher.update(block.nonce.to_be_bytes());
        hasher.update(block.reward.to_be_bytes());
        for tx in &block.transactions {
            hasher.update(&tx.from);
            hasher.update(&tx.to);
            hasher.update(tx.amount.to_be_bytes());
        }
        format!("{:x}", hasher.finalize())
    }

    fn mine_block(block: &mut Block) {
        loop {
            block.hash = Self::calculate_hash(block);
            if block.hash.starts_with(DIFFICULTY_PREFIX) {
                break;
            }
            block.nonce += 1;
        }
    }

    fn next_reward(&self) -> u64 {
        let height = self.chain.len() as u64;
        let halvings = height / HALVING_INTERVAL;
        if halvings >= 64 {
            0
        } else {
            INITIAL_REWARD >> halvings
        }
    }

    fn add_block(&mut self, miner_address: &str) {
        let prev_block = self.chain.last().unwrap();
        let reward = self.next_reward();

        let mut new_block = Block {
            index: prev_block.index + 1,
            timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
            prev_hash: prev_block.hash.clone(),
            hash: "".to_string(),
            nonce: 0,
            transactions: vec![Transaction {
                from: "COINBASE".to_string(),
                to: miner_address.to_string(),
                amount: reward,
            }],
            reward,
        };

        Self::mine_block(&mut new_block);
        self.chain.push(new_block.clone());

        let coins = reward as f64 / COINS as f64;
        println!(
            "Bloco #{} minerado! Reward: {:.8} coins | Hash: {} | Nonce: {}",
            new_block.index, coins, new_block.hash, new_block.nonce
        );
    }

    fn total_supply(&self) -> u64 {
        self.chain.iter().map(|b| b.reward).sum()
    }
}

fn main() {
    println!("Iniciando RustCoin - Supply máximo: 21.000.000 coins\n");

    let mut blockchain = Blockchain::new();
    let miner = "meu-wallet-001".to_string();

    loop {
        blockchain.add_block(&miner);

        let issued = blockchain.total_supply();
        let issued_coins = issued as f64 / COINS as f64;
        println!("Moedas emitidas até agora: {:.8} / 21.00000000\n", issued_coins);

        if issued >= TOTAL_SUPPLY {
            println!("Supply máximo atingido! Fim da emissão.");
            break;
        }

        // Controla velocidade (~1 bloco a cada 2 segundos)
        std::thread::sleep(std::time::Duration::from_secs(2));
    }

    println!("\nBlockchain finalizada com {} blocos.", blockchain.chain.len());
}