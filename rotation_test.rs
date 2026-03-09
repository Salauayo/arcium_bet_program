use anchor_lang::prelude::*;
use anchor_lang::solana_program::pubkey::Pubkey;
use rand::Rng;

#[tokio::test]
async fn rotation_test() {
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

    // --- simulate user bets ---
    let mut rng = rand::thread_rng();
    let mut total_pool = 0.0;
    let mut user_stakes = vec![];

    for i in 0..5 { // simulate 5 users
        let stake: f64 = rng.gen_range(0.01..0.1);
        let chosen_market = rng.gen_range(0..active_markets.len());
        println!("User {} bets {:.4} SOL on '{}'", i+1, stake, active_markets[chosen_market]);
        total_pool += stake;
        user_stakes.push((i, chosen_market, stake));
    }

    // --- randomly determine winners for each market ---
    let mut total_winning_stake = vec![0.0; active_markets.len()];
    let mut winners = vec![false; user_stakes.len()];

    for (idx, (user, market_idx, stake)) in user_stakes.iter().enumerate() {
        let won = rng.gen_bool(0.5);
        winners[idx] = won;
        if won {
            total_winning_stake[*market_idx] += stake;
        }
    }

    // --- calculate user rewards ---
    for (idx, (user, market_idx, stake)) in user_stakes.iter().enumerate() {
        if winners[idx] {
            let reward = stake / total_winning_stake[*market_idx] * total_pool;
            println!("User {} wins {:.4} SOL on '{}'", user+1, reward, active_markets[*market_idx]);
        } else {
            println!("User {} loses {:.4} SOL on '{}'", user+1, stake, active_markets[*market_idx]);
        }
    }

    // --- rotate markets every 72h ---
    for _ in 0..3 { // simulate 3 rotations
        if let Some(next_pred) = predictions.pop() {
            let removed_market = active_markets.remove(0);
            active_markets.push(next_pred.clone());
            println!("Rotated market: '{}' replaced '{}'", next_pred, removed_market);
        }
    }

    println!("Final active markets: {:?}", active_markets);
}
