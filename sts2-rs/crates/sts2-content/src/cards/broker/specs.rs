//! Auto-generated HeavyRamp Mod CardSpecs & Upgrade deltas (83 live cards mapped to Broker slots).
//! Ground truth: `StS2-HeavyRamp/HeavyRamp/HeavyRampCode/Cards/HeavyRampCards.cs`.

use sts2_core::cards::{CardId, CardType, TargetType};
use crate::cards::types::{CardKeywords, CardRarity, CardSpec, CardUpgradeDelta};

#[must_use]
pub const fn strike_broker() -> CardSpec {
    // HeavyRamp: HeavyStrike (HeavyStrike)
    CardSpec {
        id: CardId::StrikeBroker,
        name: "HEAVY_STRIKE",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Basic,
        base_damage: 6,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn defend_broker() -> CardSpec {
    // HeavyRamp: HeavyDefend (HeavyDefend)
    CardSpec {
        id: CardId::DefendBroker,
        name: "HEAVY_DEFEND",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Basic,
        base_damage: 0,
        base_block: 5,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn junk_dagger() -> CardSpec {
    // HeavyRamp: HeavyBlow (HeavyBlow)
    CardSpec {
        id: CardId::JunkDagger,
        name: "HEAVY_BLOW",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Basic,
        base_damage: 15,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn tattered_shield() -> CardSpec {
    CardSpec {
        id: CardId::TatteredShield,
        name: "UNUSED_TATTEREDSHIELD",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn broker_curse() -> CardSpec {
    CardSpec {
        id: CardId::BrokerCurse,
        name: "UNUSED_BROKERCURSE",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn keep_strike() -> CardSpec {
    // HeavyRamp: LevelGround (LevelGround)
    CardSpec {
        id: CardId::KeepStrike,
        name: "LEVEL_GROUND",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Common,
        base_damage: 10,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn saw_blade() -> CardSpec {
    // HeavyRamp: RecycleBin (RecycleBin)
    CardSpec {
        id: CardId::SawBlade,
        name: "RECYCLE_BIN",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn swing_bell() -> CardSpec {
    // HeavyRamp: HeavyCannon (HeavyCannon)
    CardSpec {
        id: CardId::SwingBell,
        name: "HEAVY_CANNON",
        cost: 4,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 38,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn glass_knife() -> CardSpec {
    // HeavyRamp: IronJuggernaut (IronJuggernaut)
    CardSpec {
        id: CardId::GlassKnife,
        name: "IRON_JUGGERNAUT",
        cost: 3,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn mass_seizure() -> CardSpec {
    // HeavyRamp: GravityCollapse (GravityCollapse)
    CardSpec {
        id: CardId::MassSeizure,
        name: "GRAVITY_COLLAPSE",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn stock_sort() -> CardSpec {
    // HeavyRamp: CitadelIgnition (CitadelIgnition)
    CardSpec {
        id: CardId::StockSort,
        name: "CITADEL_IGNITION",
        cost: 9,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 60,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn restock() -> CardSpec {
    // HeavyRamp: HeavyGamble (HeavyGamble)
    CardSpec {
        id: CardId::Restock,
        name: "HEAVY_GAMBLE",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn shakedown() -> CardSpec {
    // HeavyRamp: FoundryWork (FoundryWork)
    CardSpec {
        id: CardId::Shakedown,
        name: "FOUNDRY_WORK",
        cost: 2,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn cash_out() -> CardSpec {
    // HeavyRamp: DeckPeekGuard (DeckPeekGuard)
    CardSpec {
        id: CardId::CashOut,
        name: "DECK_PEEK_GUARD",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 7,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn black_deal() -> CardSpec {
    // HeavyRamp: DiscardCycle (DiscardCycle)
    CardSpec {
        id: CardId::BlackDeal,
        name: "DISCARD_CYCLE",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn loan_strike() -> CardSpec {
    // HeavyRamp: MomentumWheel (MomentumWheel)
    CardSpec {
        id: CardId::LoanStrike,
        name: "MOMENTUM_WHEEL",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn installment() -> CardSpec {
    // HeavyRamp: SecondLapStrike (SecondLapStrike)
    CardSpec {
        id: CardId::Installment,
        name: "SECOND_LAP_STRIKE",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 7,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn hush_money() -> CardSpec {
    // HeavyRamp: ShuffleBarrier (ShuffleBarrier)
    CardSpec {
        id: CardId::HushMoney,
        name: "SHUFFLE_BARRIER",
        cost: 2,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn quick_rush() -> CardSpec {
    // HeavyRamp: SolidSlash (SolidSlash)
    CardSpec {
        id: CardId::QuickRush,
        name: "SOLID_SLASH",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 7,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn stop_loss() -> CardSpec {
    // HeavyRamp: GuardStep (GuardStep)
    CardSpec {
        id: CardId::StopLoss,
        name: "GUARD_STEP",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 5,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn ward_off() -> CardSpec {
    // HeavyRamp: TwinStrike (TwinStrike)
    CardSpec {
        id: CardId::WardOff,
        name: "TWIN_STRIKE",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 6,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn stocktaking() -> CardSpec {
    // HeavyRamp: TurretShield (TurretShield)
    CardSpec {
        id: CardId::Stocktaking,
        name: "TURRET_SHIELD",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 10,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn polish_up() -> CardSpec {
    // HeavyRamp: WarBanner (WarBanner)
    CardSpec {
        id: CardId::PolishUp,
        name: "WAR_BANNER",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn triple_loan() -> CardSpec {
    // HeavyRamp: Breakthrough (Breakthrough)
    CardSpec {
        id: CardId::TripleLoan,
        name: "BREAKTHROUGH",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Rare,
        base_damage: 18,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn layaway() -> CardSpec {
    // HeavyRamp: DiscardBolt (DiscardBolt)
    CardSpec {
        id: CardId::Layaway,
        name: "DISCARD_BOLT",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 7,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn supply_route() -> CardSpec {
    // HeavyRamp: RiskyBrace (RiskyBrace)
    CardSpec {
        id: CardId::SupplyRoute,
        name: "RISKY_BRACE",
        cost: 3,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 22,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn breakage_insurance() -> CardSpec {
    // HeavyRamp: SteamBurst (SteamBurst)
    CardSpec {
        id: CardId::BreakageInsurance,
        name: "STEAM_BURST",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn rough_handling() -> CardSpec {
    // HeavyRamp: ColossusSlam (ColossusSlam)
    CardSpec {
        id: CardId::RoughHandling,
        name: "COLOSSUS_SLAM",
        cost: 8,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Rare,
        base_damage: 50,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn rusty_flurry() -> CardSpec {
    // HeavyRamp: TopDeckSmash (TopDeckSmash)
    CardSpec {
        id: CardId::RustyFlurry,
        name: "TOP_DECK_SMASH",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 8,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn patchwork() -> CardSpec {
    // HeavyRamp: ShuffleLottery (ShuffleLottery)
    CardSpec {
        id: CardId::Patchwork,
        name: "SHUFFLE_LOTTERY",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn double_down() -> CardSpec {
    // HeavyRamp: AvalancheDrop (AvalancheDrop)
    CardSpec {
        id: CardId::DoubleDown,
        name: "AVALANCHE_DROP",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Uncommon,
        base_damage: 12,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn silk_veil() -> CardSpec {
    // HeavyRamp: OverdriveWheel (OverdriveWheel)
    CardSpec {
        id: CardId::SilkVeil,
        name: "OVERDRIVE_WHEEL",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn master_blade() -> CardSpec {
    // HeavyRamp: HeavyJab (HeavyJab)
    CardSpec {
        id: CardId::MasterBlade,
        name: "HEAVY_JAB",
        cost: 0,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 4,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn trick_box() -> CardSpec {
    // HeavyRamp: OverloadGuard (OverloadGuard)
    CardSpec {
        id: CardId::TrickBox,
        name: "OVERLOAD_GUARD",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 7,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn bargain_blitz() -> CardSpec {
    // HeavyRamp: SteelGuard (SteelGuard)
    CardSpec {
        id: CardId::BargainBlitz,
        name: "STEEL_GUARD",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 10,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn replica() -> CardSpec {
    // HeavyRamp: ArmorBreak (ArmorBreak)
    CardSpec {
        id: CardId::Replica,
        name: "ARMOR_BREAK",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 11,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn clearance_sale() -> CardSpec {
    // HeavyRamp: EmergencyOverdrive (EmergencyOverdrive)
    CardSpec {
        id: CardId::ClearanceSale,
        name: "EMERGENCY_OVERDRIVE",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn sorting() -> CardSpec {
    // HeavyRamp: IronHammer (IronHammer)
    CardSpec {
        id: CardId::Sorting,
        name: "IRON_HAMMER",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 24,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn safety() -> CardSpec {
    // HeavyRamp: DelayedSweep (DelayedSweep)
    CardSpec {
        id: CardId::Safety,
        name: "DELAYED_SWEEP",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Common,
        base_damage: 5,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn connoisseur() -> CardSpec {
    // HeavyRamp: RecoilVent (RecoilVent)
    CardSpec {
        id: CardId::Connoisseur,
        name: "RECOIL_VENT",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 3,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn bulk_purchase() -> CardSpec {
    // HeavyRamp: PistonShield (PistonShield)
    CardSpec {
        id: CardId::BulkPurchase,
        name: "PISTON_SHIELD",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 3,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn extra_tab() -> CardSpec {
    // HeavyRamp: SolidGuard (SolidGuard)
    CardSpec {
        id: CardId::ExtraTab,
        name: "SOLID_GUARD",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 13,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn compound_interest() -> CardSpec {
    // HeavyRamp: TwinCannon (TwinCannon)
    CardSpec {
        id: CardId::CompoundInterest,
        name: "TWIN_CANNON",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 12,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn write_off() -> CardSpec {
    // HeavyRamp: SiegeRam (SiegeRam)
    CardSpec {
        id: CardId::WriteOff,
        name: "SIEGE_RAM",
        cost: 4,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 28,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn futures() -> CardSpec {
    // HeavyRamp: EchoSlam (EchoSlam)
    CardSpec {
        id: CardId::Futures,
        name: "ECHO_SLAM",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 14,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn guard_slash() -> CardSpec {
    // HeavyRamp: SalvageShot (SalvageShot)
    CardSpec {
        id: CardId::GuardSlash,
        name: "SALVAGE_SHOT",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 6,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn deposit() -> CardSpec {
    // HeavyRamp: FlurryStrike (FlurryStrike)
    CardSpec {
        id: CardId::Deposit,
        name: "FLURRY_STRIKE",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 4,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn chain_of_curses() -> CardSpec {
    // HeavyRamp: SteamWall (SteamWall)
    CardSpec {
        id: CardId::ChainOfCurses,
        name: "STEAM_WALL",
        cost: 3,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 14,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn return_stock() -> CardSpec {
    // HeavyRamp: BloodBoiler (BloodBoiler)
    CardSpec {
        id: CardId::ReturnStock,
        name: "BLOOD_BOILER",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn pawn_redemption() -> CardSpec {
    // HeavyRamp: SurgeDraw (SurgeDraw)
    CardSpec {
        id: CardId::PawnRedemption,
        name: "SURGE_DRAW",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn haggle_down() -> CardSpec {
    // HeavyRamp: LapReset (LapReset)
    CardSpec {
        id: CardId::HaggleDown,
        name: "LAP_RESET",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn hidden_ledger() -> CardSpec {
    // HeavyRamp: CounterWeight (CounterWeight)
    CardSpec {
        id: CardId::HiddenLedger,
        name: "COUNTER_WEIGHT",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn curse_return() -> CardSpec {
    // HeavyRamp: DelayedCharge (DelayedCharge)
    CardSpec {
        id: CardId::CurseReturn,
        name: "DELAYED_CHARGE",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn master_repair() -> CardSpec {
    // HeavyRamp: BoilerPressure (BoilerPressure)
    CardSpec {
        id: CardId::MasterRepair,
        name: "BOILER_PRESSURE",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn cash_in() -> CardSpec {
    // HeavyRamp: ScrapReactor (ScrapReactor)
    CardSpec {
        id: CardId::CashIn,
        name: "SCRAP_REACTOR",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn overflow() -> CardSpec {
    // HeavyRamp: ShuffleSurge (ShuffleSurge)
    CardSpec {
        id: CardId::Overflow,
        name: "SHUFFLE_SURGE",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn mass_collection() -> CardSpec {
    // HeavyRamp: GyroDrive (GyroDrive)
    CardSpec {
        id: CardId::MassCollection,
        name: "GYRO_DRIVE",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn rip_off() -> CardSpec {
    // HeavyRamp: OverclockCore (OverclockCore)
    CardSpec {
        id: CardId::RipOff,
        name: "OVERCLOCK_CORE",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn early_repayment() -> CardSpec {
    // HeavyRamp: Earthshaker (Earthshaker)
    CardSpec {
        id: CardId::EarlyRepayment,
        name: "EARTHSHAKER",
        cost: 6,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Rare,
        base_damage: 34,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn joint_liability() -> CardSpec {
    // HeavyRamp: MeteorHammer (MeteorHammer)
    CardSpec {
        id: CardId::JointLiability,
        name: "METEOR_HAMMER",
        cost: 5,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Rare,
        base_damage: 16,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn junk_storm() -> CardSpec {
    // HeavyRamp: CycloneBreak (CycloneBreak)
    CardSpec {
        id: CardId::JunkStorm,
        name: "CYCLONE_BREAK",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Rare,
        base_damage: 15,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn closed_today() -> CardSpec {
    // HeavyRamp: ExecutionCannon (ExecutionCannon)
    CardSpec {
        id: CardId::ClosedToday,
        name: "EXECUTION_CANNON",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Rare,
        base_damage: 16,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn on_a_roll() -> CardSpec {
    // HeavyRamp: CoreIgnite (CoreIgnite)
    CardSpec {
        id: CardId::OnARoll,
        name: "CORE_IGNITE",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn backyard() -> CardSpec {
    // HeavyRamp: BastionOrder (BastionOrder)
    CardSpec {
        id: CardId::Backyard,
        name: "BASTION_ORDER",
        cost: 5,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 30,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn all_in() -> CardSpec {
    // HeavyRamp: FullRewind (FullRewind)
    CardSpec {
        id: CardId::AllIn,
        name: "FULL_REWIND",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn unlimited_tab() -> CardSpec {
    // HeavyRamp: ReserveFuel (ReserveFuel)
    CardSpec {
        id: CardId::UnlimitedTab,
        name: "RESERVE_FUEL",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn double_contract() -> CardSpec {
    // HeavyRamp: SteelMirage (SteelMirage)
    CardSpec {
        id: CardId::DoubleContract,
        name: "STEEL_MIRAGE",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 12,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn pre_open() -> CardSpec {
    // HeavyRamp: TwinTurnEngine (TwinTurnEngine)
    CardSpec {
        id: CardId::PreOpen,
        name: "TWIN_TURN_ENGINE",
        cost: 2,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn night_flight() -> CardSpec {
    // HeavyRamp: PerpetualMotion (PerpetualMotion)
    CardSpec {
        id: CardId::NightFlight,
        name: "PERPETUAL_MOTION",
        cost: 3,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn money_laundering() -> CardSpec {
    // HeavyRamp: CitadelEngine (CitadelEngine)
    CardSpec {
        id: CardId::MoneyLaundering,
        name: "CITADEL_ENGINE",
        cost: 3,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn flip_over() -> CardSpec {
    // HeavyRamp: SupportFire (SupportFire)
    CardSpec {
        id: CardId::FlipOver,
        name: "SUPPORT_FIRE",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 6,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn curse_burst() -> CardSpec {
    // HeavyRamp: ChainIgnition (ChainIgnition)
    CardSpec {
        id: CardId::CurseBurst,
        name: "CHAIN_IGNITION",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn extravaganza() -> CardSpec {
    // HeavyRamp: BunkerTurret (BunkerTurret)
    CardSpec {
        id: CardId::Extravaganza,
        name: "BUNKER_TURRET",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 6,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn imitation() -> CardSpec {
    // HeavyRamp: TestShot (TestShot)
    CardSpec {
        id: CardId::Imitation,
        name: "TEST_SHOT",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn grand_merchant() -> CardSpec {
    // HeavyRamp: RicochetBuster (RicochetBuster)
    CardSpec {
        id: CardId::GrandMerchant,
        name: "RICOCHET_BUSTER",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 12,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn last_shot() -> CardSpec {
    // HeavyRamp: CaliberUp (CaliberUp)
    CardSpec {
        id: CardId::LastShot,
        name: "CALIBER_UP",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 7,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn scatter_shot() -> CardSpec {
    // HeavyRamp: MirrorArmor (MirrorArmor)
    CardSpec {
        id: CardId::ScatterShot,
        name: "MIRROR_ARMOR",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 12,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn night_parade() -> CardSpec {
    // HeavyRamp: VolleyOrder (VolleyOrder)
    CardSpec {
        id: CardId::NightParade,
        name: "VOLLEY_ORDER",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn return_to_sender() -> CardSpec {
    // HeavyRamp: FieldUpgrade (FieldUpgrade)
    CardSpec {
        id: CardId::ReturnToSender,
        name: "FIELD_UPGRADE",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn cash_advance() -> CardSpec {
    // HeavyRamp: AutoLoader (AutoLoader)
    CardSpec {
        id: CardId::CashAdvance,
        name: "AUTO_LOADER",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn fire_sale() -> CardSpec {
    // HeavyRamp: CycleLoader (CycleLoader)
    CardSpec {
        id: CardId::FireSale,
        name: "CYCLE_LOADER",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn margin_trading() -> CardSpec {
    // HeavyRamp: FullSalvo (FullSalvo)
    CardSpec {
        id: CardId::MarginTrading,
        name: "FULL_SALVO",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Rare,
        base_damage: 14,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn special_order() -> CardSpec {
    // HeavyRamp: OverloadSalvo (OverloadSalvo)
    CardSpec {
        id: CardId::SpecialOrder,
        name: "OVERLOAD_SALVO",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn tsukumogami() -> CardSpec {
    // HeavyRamp: HeavyBattery (HeavyBattery)
    CardSpec {
        id: CardId::Tsukumogami,
        name: "HEAVY_BATTERY",
        cost: 2,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn vip_treatment() -> CardSpec {
    // HeavyRamp: EndlessBarrage (EndlessBarrage)
    CardSpec {
        id: CardId::VipTreatment,
        name: "ENDLESS_BARRAGE",
        cost: 2,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn black_card() -> CardSpec {
    CardSpec {
        id: CardId::BlackCard,
        name: "UNUSED_BLACKCARD",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn masterpiece() -> CardSpec {
    CardSpec {
        id: CardId::Masterpiece,
        name: "UNUSED_MASTERPIECE",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn pocket_watch() -> CardSpec {
    CardSpec {
        id: CardId::PocketWatch,
        name: "UNUSED_POCKETWATCH",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn blood_dagger() -> CardSpec {
    CardSpec {
        id: CardId::BloodDagger,
        name: "UNUSED_BLOODDAGGER",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn mirror_shield() -> CardSpec {
    CardSpec {
        id: CardId::MirrorShield,
        name: "UNUSED_MIRRORSHIELD",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn heavy_weight() -> CardSpec {
    CardSpec {
        id: CardId::HeavyWeight,
        name: "UNUSED_HEAVYWEIGHT",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn polishing_cloth() -> CardSpec {
    CardSpec {
        id: CardId::PolishingCloth,
        name: "UNUSED_POLISHINGCLOTH",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn bookmark() -> CardSpec {
    CardSpec {
        id: CardId::Bookmark,
        name: "UNUSED_BOOKMARK",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn throwing_knife() -> CardSpec {
    CardSpec {
        id: CardId::ThrowingKnife,
        name: "UNUSED_THROWINGKNIFE",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn amulet() -> CardSpec {
    CardSpec {
        id: CardId::Amulet,
        name: "UNUSED_AMULET",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn price_tag() -> CardSpec {
    CardSpec {
        id: CardId::PriceTag,
        name: "UNUSED_PRICETAG",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn receipt() -> CardSpec {
    CardSpec {
        id: CardId::Receipt,
        name: "UNUSED_RECEIPT",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn firecracker() -> CardSpec {
    CardSpec {
        id: CardId::Firecracker,
        name: "UNUSED_FIRECRACKER",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn incense_wood() -> CardSpec {
    CardSpec {
        id: CardId::IncenseWood,
        name: "UNUSED_INCENSEWOOD",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn balance_scale() -> CardSpec {
    CardSpec {
        id: CardId::BalanceScale,
        name: "UNUSED_BALANCESCALE",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn hourglass() -> CardSpec {
    CardSpec {
        id: CardId::Hourglass,
        name: "UNUSED_HOURGLASS",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn triple_needles() -> CardSpec {
    CardSpec {
        id: CardId::TripleNeedles,
        name: "UNUSED_TRIPLENEEDLES",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn chime() -> CardSpec {
    CardSpec {
        id: CardId::Chime,
        name: "UNUSED_CHIME",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn brass_shield() -> CardSpec {
    CardSpec {
        id: CardId::BrassShield,
        name: "UNUSED_BRASSSHIELD",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn forged_deed() -> CardSpec {
    CardSpec {
        id: CardId::ForgedDeed,
        name: "UNUSED_FORGEDDEED",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn skull_urn() -> CardSpec {
    CardSpec {
        id: CardId::SkullUrn,
        name: "UNUSED_SKULLURN",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn treasure_chest() -> CardSpec {
    CardSpec {
        id: CardId::TreasureChest,
        name: "UNUSED_TREASURECHEST",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn lost_crown() -> CardSpec {
    CardSpec {
        id: CardId::LostCrown,
        name: "UNUSED_LOSTCROWN",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn guardian_statue() -> CardSpec {
    CardSpec {
        id: CardId::GuardianStatue,
        name: "UNUSED_GUARDIANSTATUE",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn powder_keg() -> CardSpec {
    CardSpec {
        id: CardId::PowderKeg,
        name: "UNUSED_POWDERKEG",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn heavy_hammer() -> CardSpec {
    CardSpec {
        id: CardId::HeavyHammer,
        name: "UNUSED_HEAVYHAMMER",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn scapegoat_doll() -> CardSpec {
    CardSpec {
        id: CardId::ScapegoatDoll,
        name: "UNUSED_SCAPEGOATDOLL",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn lucky_mallet() -> CardSpec {
    CardSpec {
        id: CardId::LuckyMallet,
        name: "UNUSED_LUCKYMALLET",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn guillotine() -> CardSpec {
    CardSpec {
        id: CardId::Guillotine,
        name: "UNUSED_GUILLOTINE",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn chain_bomb() -> CardSpec {
    CardSpec {
        id: CardId::ChainBomb,
        name: "UNUSED_CHAINBOMB",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn forbidden_tome() -> CardSpec {
    CardSpec {
        id: CardId::ForbiddenTome,
        name: "UNUSED_FORBIDDENTOME",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn kaleidoscope() -> CardSpec {
    CardSpec {
        id: CardId::Kaleidoscope,
        name: "UNUSED_KALEIDOSCOPE",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Special,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub fn broker_upgrade_delta(id: CardId) -> Option<CardUpgradeDelta> {
    match id {
        CardId::JunkDagger => Some(CardUpgradeDelta { cost: None, base_damage: Some(20), base_block: None, keywords: None }),
        CardId::KeepStrike => Some(CardUpgradeDelta { cost: None, base_damage: Some(14), base_block: None, keywords: None }),
        CardId::CashOut => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(10), keywords: None }),
        CardId::Installment => Some(CardUpgradeDelta { cost: None, base_damage: Some(10), base_block: None, keywords: None }),
        CardId::StopLoss => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(7), keywords: None }),
        CardId::TripleLoan => Some(CardUpgradeDelta { cost: None, base_damage: Some(24), base_block: None, keywords: None }),
        CardId::Layaway => Some(CardUpgradeDelta { cost: None, base_damage: Some(10), base_block: None, keywords: None }),
        CardId::SupplyRoute => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(28), keywords: None }),
        CardId::RoughHandling => Some(CardUpgradeDelta { cost: None, base_damage: Some(65), base_block: None, keywords: None }),
        CardId::RustyFlurry => Some(CardUpgradeDelta { cost: None, base_damage: Some(11), base_block: None, keywords: None }),
        CardId::DoubleDown => Some(CardUpgradeDelta { cost: None, base_damage: Some(16), base_block: None, keywords: None }),
        CardId::BargainBlitz => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(14), keywords: None }),
        CardId::Replica => Some(CardUpgradeDelta { cost: None, base_damage: Some(15), base_block: None, keywords: None }),
        CardId::Sorting => Some(CardUpgradeDelta { cost: None, base_damage: Some(32), base_block: None, keywords: None }),
        CardId::BulkPurchase => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(5), keywords: None }),
        CardId::ExtraTab => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(17), keywords: None }),
        CardId::CompoundInterest => Some(CardUpgradeDelta { cost: None, base_damage: Some(16), base_block: None, keywords: None }),
        CardId::WriteOff => Some(CardUpgradeDelta { cost: None, base_damage: Some(38), base_block: None, keywords: None }),
        CardId::ChainOfCurses => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(20), keywords: None }),
        CardId::EarlyRepayment => Some(CardUpgradeDelta { cost: None, base_damage: Some(46), base_block: None, keywords: None }),
        CardId::JunkStorm => Some(CardUpgradeDelta { cost: None, base_damage: Some(21), base_block: None, keywords: None }),
        CardId::DoubleContract => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(16), keywords: None }),
        CardId::FlipOver => Some(CardUpgradeDelta { cost: None, base_damage: Some(9), base_block: None, keywords: None }),
        CardId::Extravaganza => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(9), keywords: None }),
        CardId::GrandMerchant => Some(CardUpgradeDelta { cost: None, base_damage: Some(16), base_block: None, keywords: None }),
        CardId::LastShot => Some(CardUpgradeDelta { cost: None, base_damage: Some(10), base_block: None, keywords: None }),
        CardId::MarginTrading => Some(CardUpgradeDelta { cost: None, base_damage: Some(20), base_block: None, keywords: None }),
        _ => None,
    }
}
