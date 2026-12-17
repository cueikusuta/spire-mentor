# Card-game AI papers relevant to a roguelike-deckbuilder bot (window: 17 Aug 2026 – 17 Dec 2026)

Method note for the report writer: arxiv.org (and other mirrors) could not be fetched from this session (host not allowed by the network settings), and the arXiv API was blocked too. Every claim below comes from web-search result pages and their snippets of arXiv abstract/HTML/PDF pages, conference sites and aggregator pages, so nothing was read in full text. Dates marked "by ID" are inferred from the arXiv identifier prefix (YYMM) only. Papers specific to the user's own game were excluded, as instructed (see Gaps of the last section).

Relevance scale: High = directly reusable for a deckbuilder bot built from a Rust simulator, MCTS and PPO; Medium = a transferable architecture or evidence; Low = only loosely related.

## 1. Collectible / trading card games (Hearthstone, MTG, Tales of Tribute, Pokémon TCG, Yu-Gi-Oh!, etc.)

### Takeaway
Three solid in-window CCG papers turned up: an LLM-research-agent pipeline that built a Hearthstone Battlegrounds simulator and a PPO agent that reached the top of the live ladder (High); a "day-zero" MTG draft-pick model that generalises to unseen cards from card features and rules text (High); and a transformer RL agent for the deck-building CCG Tales of Tribute that scores legal actions as tokens (Medium). No in-window papers were found for Legends of Runeterra, Yu-Gi-Oh! play agents, Gwent, Marvel Snap, Shadowverse or Lorcana. The most-cited recent Pokémon TCG and MTG deck-strength papers fall just outside the window.

### Cited Findings

**[HIGH] Build, Don't Play: Self-Improving LLM Research Agents Develop a Hearthstone Battlegrounds AI That Rivals Top Players.** Changlian Ma, Limin Wang (Nanjing University / MCG-NJU). arXiv:2610.33845, Oct 2026 (one aggregator gives "Published 24 Oct 2026"). Game: Hearthstone Battlegrounds.
- Authors and ID; LLM research agents built a reproduction of the game called TavernGym and an agent called TavernAgent; rating rose from about 6,000 to about 15,000 on the live ladder; 20 pages, 8 figures, 15 tables. Sources: [arXiv abs](https://arxiv.org/abs/2610.33845), [PapersWithCode mirror](https://paperswithcode.co/paper/2610.33845)
- The system ("AutoTavern") has six LLM research agents that share a structured memory and work on three timescales. In 20 days they built TavernGym, described as the first faithful, full-content reproduction of the live game, and delivered 23 versions of TavernAgent, trained with PPO against opponents calibrated to real games. Sources: [AlphaSignal summary](https://alphasignal.ai/news/nanjing-university-s-autotavern-beats-top-hearthstone-players-with-91-decision), [arXiv PDF](https://arxiv.org/pdf/2610.33845)
- Over its last 20 records, TavernAgent averages a placement of 1.60 with 80% first places, better than the server's ten top-ranked humans (2.34 average placement, 59% firsts). On TavernBench it answers about 91% of play tasks, against at most 63% for frontier LLMs, and decides in 0.03 s against up to 26 s for the LLMs. The authors' headline: "LLM agents build far better than they play." Sources: [AlphaSignal summary](https://alphasignal.ai/news/nanjing-university-s-autotavern-beats-top-hearthstone-players-with-91-decision), [OpenTrain summary](https://www.opentrain.ai/papers/build-don-t-play-self-improving-llm-research-agents-develop-a-hearthstone-battle--arxiv-2610.33845/)
- The authors plan to open-source TavernBench and TavernGym on GitHub under MCG-NJU/AutoTavern. Source: [AlphaSignal summary](https://alphasignal.ai/news/nanjing-university-s-autotavern-beats-top-hearthstone-players-with-91-decision)
- Transfer: Battlegrounds is a shop/recruit-phase economy followed by resolved combat, structurally close to the deckbuilder's between-combat layer (shop, card rewards, relics). The paper's evidence backs the user's split (LLMs write the simulator and tooling; a fast neural policy plays). The ideas of calibrating training opponents to real games and of a TavernBench-style benchmark of expert decisions (scored by decision accuracy and latency) carry over directly to a run-level policy.

**[HIGH] DraftFM: A Foundation Model for Day-Zero Drafting in Magic: The Gathering.** Brian Ward. arXiv:2608.19568, submitted 20 Aug 2026 (arXiv abs page; ArXivSignals lists 21 Aug). Also on SSRN. Game: MTG booster draft (17Lands-style human pick data).
- Submitted 20 Aug 2026; cs.LG, cross-listed to cs.AI; 28 pages, 6 figures, 13 tables. The model is a discrete-choice policy that scores the cards in the current pack given the drafted pool and the draft state. The paper includes a sealed, pre-registered forecast published about 36 hours before a set's release. Source: [arXiv abs](https://arxiv.org/abs/2608.19568)
- Abstract-level figures: a 1.6M-parameter network trained on 149 million human picks from 29 expansions, reaching 50.8%, 60.4% and 56.7% top-1 agreement on three expansions withheld entirely, against about 7% uniform chance at the opening pick. Source: [arXiv PDF](https://arxiv.org/pdf/2608.19568). **Conflict:** another source describes training on 169,932,378 picks across 32 sets and a "frozen MSH evaluation" at 57.0% top-1 agreement with high-win-rate players. This may be a later version or the project page. [Search summary of SSRN/GitHub/Pith pages](https://github.com/brianward92/draftfm)
- Each card is a frozen 775-dimensional feature vector (391 structured Scryfall features plus a 384-dimensional sentence embedding of the rules text), with no card or set identity, which is what makes day-zero use possible. Source: [GitHub draftfm](https://github.com/brianward92/draftfm), [SSRN](https://papers.ssrn.com/sol3/papers.cfm?abstract_id=7257098)
- A reviewer notes that BRO, FDN and MSH were development sets used to select model width, so there is no never-inspected holdout. Source: [Pith review](https://pith.science/paper/2608.19568)
- Transfer: this is directly a card-reward / shop ranker design. Score candidate cards from content features (cost, type, keywords, rules-text embedding) conditioned on the current deck ("pool") and run state, instead of from card IDs, so the ranker generalises to new or rebalanced cards after a patch. The discrete-choice (softmax over offered options) framing matches "pick one of 3 or skip". Use their holdout caveat as a warning when evaluating the user's own ranker.

**[MEDIUM] A Transformer-Based Architecture for Reinforcement Learning in Tales of Tribute.** Dominik Budzki, Jakub Kowalski. IEEE CoG 2026 (conference 1–4 Sept 2026, Madrid; IEEE Xplore doc 11778743); arXiv:2612.18784 (listed 11 Dec 2026). Game: Tales of Tribute (Scripts of Tribute framework).
- An RL agent that uses a transformer to reason over embedded representations of game states and legal actions, built on Scripts of Tribute, the framework of the Tales of Tribute AI Competition. It outperforms a previously published purely neural agent and is competitive with strong search-based agents. Sources: [deeplearn.org mirror](https://deeplearn.org/arxiv/893603/a-transformer-based-architecture-for-reinforcement-learning-in-tales-of-tribute), [IEEE Xplore](https://ieeexplore.ieee.org/document/11778743/), [arXiv PDF](https://arxiv.org/pdf/2612.18784)
- Tales of Tribute is "a two-player deck-building card game" released with The Elder Scrolls Online's High Isle chapter. Source: [ToT competition paper](https://arxiv.org/pdf/2305.08234). One source notes it has no pre-game deck-construction step; the deck grows in play. Source: [search result summary](https://arxiv.org/html/2410.06299v1)
- Transfer: putting legal actions in as tokens and scoring them with attention handles variable action sets (cards in hand times targets, shop slots) without a fixed action head. That suits both the PPO run policy and a combat prior or value net for MCTS. A neural agent "competitive with search-based agents" is also a useful data point for the user's question of when the MCTS budget can be cut.

**Near misses (relevant but first released before 17 Aug 2026; exclude from the dated list):**
- *Predicting Drafted Deck Strength for "Magic: the Gathering"*, Tomas Rigaux and Hisashi Kashima. arXiv:2607.04782 (July 2026); CoG 2026 auxiliary paper, 10-minute talk on 1 Sept 2026. Introduces DraftEncoder, an encoder model that predicts drafted-deck outcomes and beats linear baselines on real draft data. Sources: [arXiv abs](https://arxiv.org/abs/2607.04782), [CoG 2026 accepted papers](https://cog2026.org/acceptedpapers). Relevant as a deck-value head (predicting the strength of a whole deck), but arXiv v1 predates the window.
- *PTCG-Bench: Can LLM Agents Master Pokémon Trading Card Game?*, arXiv:2605.29653 (May 2026), EMNLP 2026 Findings. LLM-agent benchmark; reports a 665-point Glicko-2 gap between the best (Gemini 3.1 Pro) and worst (GPT-5.4 Nano) agents. Sources: [arXiv abs](https://arxiv.org/abs/2605.29653v1), [GitHub](https://github.com/zjunet/PTCG-Bench)
- *Causal Reinforcement Learning for Complex Card Games: A Magic The Gathering Benchmark*, arXiv:2605.06066 (May 2026). Gymnasium MTG benchmark with a 478-action masked discrete action space and five Standard archetypes. Compares masked PPO with a causal-world-model variant. Source: [arXiv abs](https://arxiv.org/abs/2605.06066)
- *Deciding winning strategies in Yu-Gi-Oh! TCG is hard*, arXiv:2603.02863 (Mar 2026). Computability result, not an agent. Source: [arXiv](https://arxiv.org/pdf/2603.02863)

### Inferences
- The strongest CCG result in the window (Build, Don't Play) is a system-engineering result, not a new algorithm: a faithful simulator plus PPO plus calibrated opponents. That is the same recipe as the user's stack, which supports investing in simulator fidelity and evaluation infrastructure over exotic algorithms.
- DraftFM and the Tales of Tribute transformer agree on one design trend: represent cards and actions by content features or tokens rather than by fixed IDs or fixed heads. Both suit a deckbuilder whose card pool changes with patches.

### Gaps
- Could not open full texts, so method details (network sizes, training compute, ablations) for Build, Don't Play and the Tales of Tribute transformer are not verified beyond abstracts and summaries. One aggregator flagged an unusual model name in the Build, Don't Play benchmark table. Treat the numbers as the authors' claims.
- DraftFM's dataset size and accuracy figures conflict between sources (149M picks over 29 sets vs 170M over 32 sets); likely a version difference, unconfirmed.
- No in-window papers found on Legends of Runeterra, Yu-Gi-Oh! play agents, Gwent, Marvel Snap, Shadowverse, Lorcana, Legends of Code and Magic, or new Hearthstone constructed deck building (searches returned only pre-2026 work).

## 2. Deckbuilding and roguelike-deckbuilder games (Balatro, Dominion, Monster Train, etc.) and testbeds

### Takeaway
The single most transferable paper in the window is the Balatro RL paper (EXAG 2026): a Rust simulator, plus a two-policy PPO split into a tactical in-round policy and a strategic shop policy, plus a shared card-token encoder. It reports that the long-horizon strategic (shop) layer is still the open problem and does not claim run wins. A new Dominion RL environment was accepted at CoG 2026, but only its title could be verified.

### Cited Findings

**[HIGH] Reinforcement Learning for the Game of Balatro: A Fast Simulator and Two-Policy Training Approach.** Ajay Vikram Periasami, Anjaneya Gupta, Ethan Cheng, Ivan Rosales. arXiv:2610.39049, submitted 28 Oct 2026; accepted at EXAG 2026 (AIIDE Workshop on Experimental AI in Games, held 9–10 Nov 2026). Game: Balatro (roguelike deckbuilder).
- Authors, EXAG 2026 acceptance, and the two-policy design: a tactical "blind" policy and a strategic shop policy trained jointly over a shared game state with per-agent reward routing. The shop policy acts whenever the game leaves a blind: in the shop, when opening a pack, and at the blind-select prompt. Both are trained with Ray RLlib's multi-agent PPO. Sources: [arXiv abs v1](https://arxiv.org/abs/2610.39049v1), [arXiv HTML](https://arxiv.org/html/2610.39049v1)
- They built a custom high-performance Rust simulator because existing Balatro RL setups run on outdated game versions whose balance patches changed core scoring. Source: [arXiv PDF](https://arxiv.org/pdf/2610.39049)
- Every item (shop, pack or owned; jokers, playing cards, consumables) becomes a token through the same UniversalCardEncoder that the blind policy uses. The shop agent gets two dense shaping signals, including a joker-growth bonus for increasing the number of owned jokers. Sources: [arXiv HTML](https://arxiv.org/html/2610.39049v1), [Bytez mirror](https://bytez.com/docs/arxiv/2610.39049/paper)
- Results: single-agent baselines oscillated between greedy and hoarding modes and did not stably clear early blinds, while the two-policy split helped. The authors do not establish that the agent wins runs and name the long-horizon strategic layer as the main open gap. Related work covers BalatroBench/BalatroLLM, which evaluate LLM agents through a BalatroBot websocket interface to the live game. Sources: [arXiv HTML](https://arxiv.org/html/2610.39049v1), [arXiv PDF](https://arxiv.org/pdf/2610.39049)
- Submission date 28 Oct 2026. Source: [search result for arXiv 2610.39049v1](https://arxiv.org/abs/2610.39049v1)
- Transfer: this is the closest published analogue to the user's architecture (fast Rust engine; separate tactical and strategic decision layers; PPO). Directly reusable ideas: (a) a shared card/relic/potion token encoder used by both the combat model and the run-level policy; (b) per-layer reward routing; (c) their reported failure mode, a single policy oscillating between greedy and hoarding economies, as a diagnostic for the user's shop/gold behaviour; (d) the caution about dense shaping such as "joker growth" (an analogue would be a deck-size or relic-count bonus), which can bias deck composition. Their own honest "no run wins" result means the user's run-level PPO plus MCTS combat stack is probably already ahead. Cite it as a comparison point, not as a state of the art.

**[MEDIUM, content unverified] Introducing the Dominion Learning Environment for Stochastic Long-Horizon Combinatorial Reinforcement Learning.** Timo Bertram. IEEE CoG 2026 (1–4 Sept 2026), paper 138, AI for Game Playing track. Game: Dominion.
- Listed on the CoG 2026 accepted-papers page; only the title, author and track could be verified. Source: [CoG 2026 accepted papers](https://cog2026.org/acceptedpapers)
- Transfer (from the title only): a new RL environment for a deck-building game framed around stochastic draws, long horizons and combinatorial choices. If it is released, it could serve as an external benchmark for the user's card-pick and deck-composition methods. Whether an earlier preprint exists, which would move its first-release date out of the window, is unknown.

**Excluded / out of window, but useful context:**
- *"Pharos Night: Crown Pursuit": An AI-Native Deck-Building and Tactical Arena Game Design Based on Multi-Agent Systems*, arXiv:2608.12216. A Unity game where ChatGLM-driven mechanics let players synthesise magic cards; it is a game-design and player-study paper, not a bot. Source: [arXiv abs](https://arxiv.org/abs/2608.12216). Its exact date is unverified: the ID is lower than DraftFM's (2608.19568, 20 Aug), so it was probably submitted before 17 Aug. Excluded.
- *Mazocarta: A Seeded Procedural Deckbuilder for Instrumented Game Development*, arXiv:2605.08319 (May 2026). An open-source deckbuilder built for automated playtesting and balance probes. Source: [arXiv PDF](https://arxiv.org/pdf/2605.08319). Out of window.
- A Feb 2026 Aalborg master's thesis on behavioural cloning for Scripts of Tribute: its bot won only 12–15% against the strongest CoG 2025 MCTS bots, though it consistently beat heuristic bots. Source: [AAU thesis PDF](https://projekter.aau.dk/projekter/files/822057972/MasterThesis_LT_02_2026.pdf). Out of window and not a paper.

### Inferences
- Balatro and the user's game share the "tactical layer plus economy/shop layer" decomposition, and the Balatro paper found that a single flat policy fails at the economy layer. That supports keeping combat (MCTS) and run decisions (PPO) separate, while sharing representations through a common card encoder.
- Academic deckbuilder testbeds (Dominion, Tales of Tribute) keep converging on search-competitive neural agents, so a well-trained policy prior should let the user cut the MCTS budget without large strength loss. This is inference, not shown directly for single-player roguelikes.

### Gaps
- No in-window papers found for Monster Train, Inscryption, Ascension, Star Realms, or new TAG / RLCard / OpenSpiel card-game releases.
- The full EXAG 2026 accepted-paper list could not be retrieved, so other EXAG card-game papers may exist. One "ALT-AIIDE 2026" page listing an Exploding Kittens paper appears to be a parody site and was not used.
- The contents of the Dominion Learning Environment paper (method, baselines, whether code is released) are unknown.

## 3. Card valuation, synergy modelling, deck optimisation, draft/pick recommendation, balance/playtesting

### Takeaway
In-window work on explicit card valuation and deck optimisation is thin. DraftFM is the main in-window pick model, and its key idea is feature- and text-based card representations that generalise to unseen cards. Balance and automated-playtesting work found in 2026 (RuleSmith, Mazocarta) predates the window.

### Cited Findings
- **DraftFM** (see section 1) is the in-window card-valuation contribution: a discrete-choice policy over offered cards, conditioned on the drafted pool and draft state, with identity-free card features (Scryfall attributes plus a rules-text sentence embedding). Sources: [arXiv abs](https://arxiv.org/abs/2608.19568), [GitHub draftfm](https://github.com/brianward92/draftfm)
- DraftFM's author published a sealed pre-release ranking of every card in a new set (The Hobbit, HOB) by how strongly the model would take it as the first pick of the first pack. This is a pre-registered test of zero-shot card valuation. Source: [GitHub draftfm](https://github.com/brianward92/draftfm)
- The Balatro paper's shared UniversalCardEncoder, which tokenises jokers, playing cards and consumables in one space, is an implicit card-valuation and synergy model learned through PPO. Source: [arXiv HTML](https://arxiv.org/html/2610.39049v1)
- Out of window: *RuleSmith: Multi-Agent LLMs for Automated Game Balancing* (arXiv:2602.06232, Feb 2026; NeurIPS 2026). LLM agents play a parameterised game while Bayesian optimisation searches rule settings, on a civilisation-style game (CivMini), not a card game. Source: [arXiv abs](https://arxiv.org/abs/2602.06232)
- Out of window: *Predicting Drafted Deck Strength* (DraftEncoder; July 2026) is the closest to a whole-deck value model. Source: [arXiv abs](https://arxiv.org/abs/2607.04782)

### Inferences
- For the user's card-reward and shop ranker, the most promising pattern in recent work is content-based card embeddings (structured attributes plus a text embedding of the card description) fed into a set or transformer encoder of the current deck, trained as a discrete choice over offered options. This combines DraftFM's representation with the Balatro and Tales of Tribute token-based policies.

### Gaps
- No in-window papers found on synergy graphs, combinatorial deck optimisation (MAP-Elites, quality-diversity, ILP) or agent-based balance testing for card games. The most recent such work found (Hearthstone MAP-Elites deck building) is from 2019–2021.

## 4. Other card games where techniques transfer (Mahjong, DouDizhu/GuanDan, Skat/trick-taking, Hanabi)

### Takeaway
Two in-window papers carry transferable lessons. Field-Time Transformers (Nov 2026 by ID) report that a single-forward-pass structured-attention policy beats search-augmented agents in Hanabi, DouDizhu and GuanDan. "Text Is the Bottleneck" (Oct 2026 by ID) finds that a tiny convolutional board encoder beats every text-prompted LLM it trained at imitating a strong Mahjong AI. A Skat belief-inference paper and several Hanabi convention papers are only loosely relevant.

### Cited Findings

**[MEDIUM] Field-Time Transformers: Universal Model Architecture for Imperfect-Information Games by Structured Attention.** Authors not verified. arXiv:2611.35759, Nov 2026 by ID. Games: Hanabi, DouDizhu, GuanDan.
- Treats the observation history as a grid of fields over time. It attends across the fields of each observation and along each field's history, then reads each action from its field. With one forward pass per decision it reportedly beats published Hanabi results at every player count, including agents with test-time policy improvement. The five-player Hanabi perfect-game rate rises from 58% to 89%, and ablations attribute the gain to the architecture. With only the input tokens and readouts game-specific, the agents beat the released DouDizhu and GuanDan agents, including Ataraxos with test-time policy improvement. Source: [arXiv PDF](https://arxiv.org/pdf/2611.35759)
- Transfer: a deckbuilder combat state is naturally "fields" (hand slots, draw/discard/exhaust piles, each enemy's intent and powers, player powers) evolving over turns. A field-by-time attention encoder could replace flat MLP state encodings in the user's value, ranker or prior nets. The claim that a search-free policy beats search-augmented ones is also relevant to the user's MCTS budget trade-offs.

**[MEDIUM] Text Is the Bottleneck: A Small-Scale Replication of LLM Game Playing in Riichi Mahjong.** Authors not verified. arXiv:2610.34791, Oct 2026 by ID. Game: Riichi Mahjong.
- Abstract snippet: a 2.6M-parameter convolutional board encoder agrees with the strong Mahjong AI Mortal on 80.6% of test decisions, above every text-prompt LLM the authors train (best 77.8%). Source: [arXiv HTML v1](https://arxiv.org/html/2610.34791v1). A second search could only retrieve the reference list (which cites Mortal v4 checkpoints, TinySwallow-1.5B and the Qwen2.5/Qwen3 reports), so the numbers come from one snippet. Source: [arXiv PDF](https://arxiv.org/pdf/2610.34791)
- Transfer: evidence that for fast tactical card decisions, a small structured encoder distilled from a strong engine beats LLMs fine-tuned on text renderings. That supports distilling MCTS or PPO behaviour into compact ONNX nets rather than putting an LLM in the decision loop.

**[LOW] Inner-Learning: From Hand-Coded Beliefs to Declarative Knowledge in Trick-Taking Games.** Stefan Edelkamp. arXiv:2610.38304, Oct 2026. Game: Skat (claims generalisation to Bridge, Belote, Hearts, Spades).
- Extracts a state-of-the-art Skat player's hand-coded inference rules into a domain-specific language whose core primitive says a player cannot hold any card in a given set. Confidence parameters link the rules to probabilistic belief updates, and belief-based early-game inference hands over to exact endgame solvers once the state space collapses. Sources: [arXiv abs](https://arxiv.org/abs/2610.38304), [ArXivSignals](https://arxivsignals.io/papers/2610.38304)
- The 122-rule declarative engine raised win percentage by about 0.44 points and average score by about 6.6 over the hand-coded original, over 83,844 self-play games (standard error of the win-rate difference about 0.17 points). Human-annotated rules added about 0.04 points (within noise), and a cardinality layer about 0.71 points. Source: [arXiv PDF](https://arxiv.org/pdf/2610.38304)
- Transfer: weak. The useful idea is a phase-dependent switch from belief-based (sampled) reasoning to exact solving once the unknowns collapse. An analogue: once the draw pile's remaining order or contents are fully determined late in a combat, switch the MCTS from chance-node sampling to exact search.

**[LOW] Hanabi convention / coordination papers (in window by ID; little transfer to a single-player deckbuilder):**
- *The Convention Gap: Towards Measuring Implicit Communication in Cooperative AI Evaluation*, arXiv:2609.11489 (v3 seen; v1 date not verified). Uses Hanabi's finite deck and deterministic hint constraints to compute posteriors exactly. Source: [arXiv HTML v3](https://arxiv.org/html/2609.11489v3)
- *Do LLMs Act on What They Know? From Partner Representations to Cooperative Actions*, arXiv:2610.08129 (Oct 2026 by ID). A Hanabi-derived two-player environment with undisclosed partner conventions. Source: [arXiv HTML](https://arxiv.org/html/2610.08129v1)
- *What and Where in Identifying and Quantifying Conventions in Humans and AI Agents*, Fukushima and Puphal, arXiv:2610.20205 (Oct 2026 by ID). Source: [ArXivSignals](https://arxivsignals.io/papers/2610.20205)
- *Coding Agents Are Zero-Shot Coordinators*, arXiv:2611.37528 (Nov 2026 by ID). Only a results table was visible; claims unverified. Source: [arXiv PDF](https://arxiv.org/pdf/2611.37528)

**Out-of-window context (useful but before 17 Aug 2026):** Mahjax, a JAX GPU Riichi Mahjong simulator (arXiv:2605.20577, [abs](https://arxiv.org/abs/2605.20577)); the VRPO paper arguing GAE falls short in imperfect-information self-play, with a new DouDizhu state of the art over PerfectDou (arXiv:2605.19235, [PDF](https://arxiv.org/pdf/2605.19235)); Valet, a testbed of 21 traditional imperfect-information card games (arXiv:2603.03252, [HTML](https://arxiv.org/html/2603.03252)); OpenGuanDan (arXiv:2602.00676, [abs](https://arxiv.org/abs/2602.00676)).

### Inferences
- In this window, the transferable signal from classical card-game AI is architectural (structured attention over entity-by-time tokens) and about distillation (small structured nets beat text LLMs), not about new search algorithms.
- The VRPO / "GAE falls short" result (out of window) could matter to the user's PPO run-level training, since GAE is PPO's default advantage estimator. But it concerns multi-agent imperfect-information self-play, not single-player stochastic MDPs, so the transfer is uncertain.

### Gaps
- Authors and exact v1 dates for Field-Time Transformers and "Text Is the Bottleneck" could not be verified, because arXiv abstract pages were unreachable.
- No in-window poker or Bridge papers were checked in depth; generic imperfect-information RL is assumed to be covered by other researchers.
- Adjacent, not card-specific, and unverified: *Compiled Agency: Coding Agents as Game AI Researchers -- from a Roguelike to StarCraft II and Civilization* (arXiv:2609.18996, Sept 2026 by ID; [PDF](https://arxiv.org/pdf/2609.18996)). Only its reference list was retrievable. It may be relevant to the LLM-agents researcher, alongside Build, Don't Play.
- Several in-window arXiv papers specific to the user's own game surfaced incidentally in the searches (IDs 2611.31076, 2612.14299, 2611.12088, 2611.37737). They were excluded per the constraints and not examined.
