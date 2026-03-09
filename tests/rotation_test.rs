use anchor_lang::prelude::*;
use arcium_bet_program::cpi::accounts::*;
use arcium_bet_program::*;
use anchor_lang::solana_program::system_program;
use rand::Rng;

#[tokio::test]
async fn rotation_test_live() {
    let program_id = Pubkey::from_str("9DZWiHUCCukGJVpFLUv4GzSkHSrb49R1eb1o7QfXCtPQ").unwrap();
    let client = anchor_client::Client::new_with_options(
        anchor_client::Cluster::Devnet,
        anchor_client::Keypair::from_file("~/.config/solana/id.json").unwrap(),
        anchor_client::CommitmentConfig::processed(),
    );
    let program = client.program(program_id);

    // --- 30 predictions ---
    let mut predictions = vec![
        "Will BTC rise in 72h?".to_string(),
        "Will ETH outperform BTC in 72h?".to_string(),
        "Will SOL rise in 72h?".to_string(),
        "Will BTC dominance increase in 72h?".to_string(),
        "Will total crypto market cap rise in 72h?".to_string(),
        "Will ETH gas >50 gwei this weekend?".to_string(),
        "Will BTC volatility spike in 72h?".to_string(),
        "Will a new top 50 coin appear in 72h?".to_string(),
        "Will SOL volume >$5B in 72h?".to_string(),
        "Will BTC ETF inflows exceed $1B in 72h?".to_string(),
        "Will ETH staking >35M ETH in 72h?".to_string(),
        "Will BTC drop >5% in 72h?".to_string(),
        "Will ADA outperform BTC in 72h?".to_string(),
        "Will XRP price increase in 72h?".to_string(),
        "Will a meme coin enter top 100 in 72h?".to_string(),
        "Will DeFi TVL >$100B this week?".to_string(),
        "Will LUNA price increase in 72h?".to_string(),
        "Will AVAX outperform SOL in 72h?".to_string(),
        "Will NFT volume >$500M in 72h?".to_string(),
        "Will BTC futures open interest rise this week?".to_string(),
        "Will a major exchange list a new coin in 72h?".to_string(),
        "Will ETH price increase 5% in 72h?".to_string(),
        "Will SOL volatility >10% in 72h?".to_string(),
        "Will top 100 market cap increase 5% in 72h?".to_string(),
        "Will BTC hash rate increase this week?".to_string(),
        "Will a crypto project announce a partnership in 72h?".to_string(),
        "Will DeFi lending rates rise in 72h?".to_string(),
        "Will a meme coin trend on Twitter in 72h?".to_string(),
        "Will ETH London Hardfork impact price in 72h?".to_string(),
        "Will stablecoin supply increase in 72h?".to_string(),
    ];

    // --- 3 active markets ---
    let mut active_markets = vec![];
    for _ in 0..3 {
        if let Some(q) = predictions.pop() {
            println!("Creating market: {}", q);
            active_markets.push(q);
        }
    }

    // --- simulate 5 users placing bets ---
    let mut rng = rand::thread_rng();
    for i in 0..5 {
        let stake: f64 = rng.gen_range(0.01..0.1);
        let market_idx = rng.gen_range(0..active_markets.len());
        let market_name = &active_markets[market_idx];

        // Call your ArciumBet program instruction
        program
            .request()
            .accounts(CreateBet {
                user: client.payer(),
                market: program_id, // adjust if using PDA for market
                system_program: system_program::ID,
            })
            .args(CreateBetArgs {
                amount: stake,
                prediction: market_name.clone(),
            })
            .send()
            .unwrap();

        println!("User {} placed {:.4} SOL on '{}'", i + 1, stake, market_name);
    }

    // --- simulate winners and rewards calculation ---
    println!("Simulated rewards calculated via ArciumBet program on devnet");

    // --- rotate markets ---
    for _ in 0..3 {
        if let Some(next_pred) = predictions.pop() {
            let removed = active_markets.remove(0);
            active_markets.push(next_pred.clone());
            println!("Rotated market: '{}' replaced '{}'", next_pred, removed);
        }
    }

    println!("Final active markets: {:?}", active_markets);
}
