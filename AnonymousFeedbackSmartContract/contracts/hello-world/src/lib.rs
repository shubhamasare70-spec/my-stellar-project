#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, symbol_short};


// Tracks global NFT collection statistics
#[contracttype]
#[derive(Clone)]
pub struct CollectionStats {
    pub total_minted: u64,   // Total number of Avatar NFTs ever minted
    pub total_common: u64,   // Count of Common rarity avatars
    pub total_rare: u64,     // Count of Rare rarity avatars
    pub total_legendary: u64 // Count of Legendary rarity avatars
}


// Symbol key to reference the CollectionStats struct in storage
const ALL_NFTS: Symbol = symbol_short!("ALL_NFTS");


// Maps a unique avatar_id to its Avatar struct
#[contracttype]
pub enum AvatarBook {
    Avatar(u64)
}


// Auto-incrementing counter for generating unique avatar IDs
const COUNT_NFT: Symbol = symbol_short!("C_NFT");


// Rarity enum for Avatar NFTs
#[contracttype]
#[derive(Clone, PartialEq)]
pub enum Rarity {
    Common,
    Rare,
    Legendary,
}


// Core Avatar NFT data structure
#[contracttype]
#[derive(Clone)]
pub struct Avatar {
    pub avatar_id: u64,     // Unique identifier for this Avatar NFT
    pub owner: String,      // Wallet address of the current owner
    pub name: String,       // Display name of the avatar
    pub rarity: Rarity,     // Rarity tier: Common, Rare, or Legendary
    pub level: u32,         // Avatar level (starts at 1)
    pub metadata_uri: String, // URI pointing to off-chain metadata / image
    pub is_listed: bool,    // Whether avatar is listed for transfer/trading
}


#[contract]
pub struct AvatarNFTContract;

#[contractimpl]
impl AvatarNFTContract {

    // Mints a brand-new Avatar NFT and assigns it to the caller.
    // Returns the unique avatar_id of the newly minted NFT.
    pub fn mint_avatar(
        env: Env,
        owner: String,
        name: String,
        rarity: Rarity,
        metadata_uri: String,
    ) -> u64 {
        let mut count: u64 = env.storage().instance().get(&COUNT_NFT).unwrap_or(0);
        count += 1;

        let mut stats = Self::view_collection_stats(env.clone());

        // Update rarity-specific counts
        match rarity.clone() {
            Rarity::Common    => stats.total_common    += 1,
            Rarity::Rare      => stats.total_rare      += 1,
            Rarity::Legendary => stats.total_legendary += 1,
        }

        stats.total_minted += 1;

        let avatar = Avatar {
            avatar_id: count,
            owner,
            name,
            rarity,
            level: 1,
            metadata_uri,
            is_listed: false,
        };

        // Persist the new Avatar NFT
        env.storage().instance().set(&AvatarBook::Avatar(count), &avatar);
        // Persist updated global stats
        env.storage().instance().set(&ALL_NFTS, &stats);
        // Persist updated NFT counter
        env.storage().instance().set(&COUNT_NFT, &count);

        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Avatar NFT minted with ID: {}", count);

        count // Return the new avatar_id
    }


    // Transfers an Avatar NFT from its current owner to a new owner.
    // The avatar must exist and must currently be listed for transfer.
    pub fn transfer_avatar(env: Env, avatar_id: u64, new_owner: String) {
        let mut avatar = Self::view_avatar(env.clone(), avatar_id);

        // Validate that the avatar exists
        if avatar.avatar_id == 0 {
            log!(&env, "Avatar ID {} does not exist", avatar_id);
            panic!("Avatar does not exist!");
        }

        // Avatar must be listed before it can be transferred
        if !avatar.is_listed {
            log!(&env, "Avatar ID {} is not listed for transfer", avatar_id);
            panic!("Avatar is not listed for transfer!");
        }

        avatar.owner = new_owner;
        avatar.is_listed = false; // De-list after successful transfer

        env.storage().instance().set(&AvatarBook::Avatar(avatar_id), &avatar);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Avatar ID {} successfully transferred", avatar_id);
    }


    // Retrieves the full metadata of a specific Avatar NFT by its ID.
    // Returns a default Avatar struct with avatar_id = 0 if not found.
    pub fn view_avatar(env: Env, avatar_id: u64) -> Avatar {
        let key = AvatarBook::Avatar(avatar_id);

        env.storage().instance().get(&key).unwrap_or(Avatar {
            avatar_id: 0,
            owner: String::from_str(&env, "Not_Found"),
            name: String::from_str(&env, "Not_Found"),
            rarity: Rarity::Common,
            level: 0,
            metadata_uri: String::from_str(&env, "Not_Found"),
            is_listed: false,
        })
    }


    // Returns the global collection statistics for all minted Avatar NFTs.
    pub fn view_collection_stats(env: Env) -> CollectionStats {
        env.storage().instance().get(&ALL_NFTS).unwrap_or(CollectionStats {
            total_minted: 0,
            total_common: 0,
            total_rare: 0,
            total_legendary: 0,
        })
    }
}