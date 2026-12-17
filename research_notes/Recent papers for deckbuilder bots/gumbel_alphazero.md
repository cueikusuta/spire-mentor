# Gumbel AlphaZero / MuZero family and AlphaZero-style policy-improvement search (papers first released 17 Aug – 17 Dec 2026)

Coverage: systematic arXiv API sweeps restricted to submittedDate 2026-08-17..2026-12-17 (abs: Gumbel [114 hits, 1 relevant], AlphaZero, MuZero, EfficientZero/LightZero/Sampled/Stochastic MuZero, "sequential halving", "expert iteration", MCTS, "Monte Carlo tree search", policy improvement + search, tree search + PPO/policy gradient, chance nodes/expectimax, self-play + search, card-game terms), plus OpenReview keyword search of ICLR 2027 submissions and NeurIPS 2026 papers, plus PyPI release metadata for mctx/pgx/LightZero/open_spiel. The eight ALREADY-FOUND papers are not repeated. Papers specific to the user's own game turned up in a generic card-game query and were excluded as instructed.

Ratings at a glance (detail below):
- High: Towards Optimal Policy Improvement (2610.01566)
- Medium: Robust Stochastic Zero (OpenReview, ICLR 2027 submission); Recommender regret / regularised MCTS (2610.32910); OPTS-TTPO tree search + PPO (2609.40035); Beyond Search-Imitation (2608.27757); Searching Beyond the Data, MOBA drafting (2611.38323); Unsound Search with Policy and Value Networks in Legends of Code and Magic (2609.06816); Engineering Efficient Self-Play Chess (2609.37447); Graph-Based Stochastic Power-UCT (2609.19956)
- Low-Medium: Search-Tree Scaling in Parallel MCTS (NeurIPS 2026); Expert Iteration vs GRPO matched-budget (2612.08936); When Search Teaches Style (OpenReview)
- Low: Belief Embedding Tree Search (2610.15046); LASER / Learning Where to Search (OpenReview); SuperZero (2612.11802); Is MCTS Just Every-Visit MC Control? (2608.27985)

## Q1. Gumbel AlphaZero/MuZero follow-ups: Sequential Halving variants, completed-Q targets, low simulation budgets, policy-improvement guarantees, stochastic environments / chance nodes

### Takeaway
The window is thin for direct Gumbel follow-ups. Besides the already-found Iterative Gumbel Planning, only one in-window paper changes the GumbelMCTS policy-improvement operator itself: "Towards Optimal Policy Improvement" (Oct 2026). It adds an uncertainty-aware greedification operator and an action-value head, and gains +108 to +277 Elo in 9x9 Go, but the gain is not clear at the smallest budgets (8–24 simulations). For chance nodes, the only new AlphaZero-family work is an OpenReview-only Stochastic AlphaZero robustness extension (afterstates plus chance events). No Gumbel Stochastic MuZero paper or new Sequential Halving variant for tree search appeared.

### Cited Findings
**Towards Optimal Policy Improvement** (rating: High)
- Authors: Yaniv Oren, Viliam Vadocz, Wiktor Zabka, Thomas Evers, Jan Robine, Wendelin Böhmer, Matthijs T. J. Spaan, Martha White, Hendrik Baier, Fenghui Yu. arXiv v1 2026-10-01. Also an ICLR 2027 submission (OpenReview vaA64XGTas, public 2026-10-03). — [arXiv 2610.01566](https://arxiv.org/abs/2610.01566); [OpenReview](https://openreview.net/forum?id=vaA64XGTas)
- Defines "optimal policy improvement" as the best policy reachable in one update under constraints. Shows that optimal improvement restricted to a set of states is equivalent to solving an induced MDP, so planning is a path to optimal improvement. It then derives a greedification operator (I_opt) that is optimal when evaluation is approximate, framed as decision-making under uncertainty. Reports gains across GumbelAlphaZero, SAC, ReBRAC and Generalized Policy Iteration. — [arXiv 2610.01566](https://arxiv.org/abs/2610.01566)
- The paper spells out that GumbelMCTS uses the regularised operator I_reg ∝ π·exp(Q/η) with completed Q-values in three places: (I) root policy improvement after search, (II) driving the root search through Sequential Halving, and (III) in-tree action selection. Completed-Q substitutes a π-weighted V prediction for unsearched actions. The authors argue this averaging lowers error variance, which they confirm with an empirical proxy. — [arXiv 2610.01566 (HTML)](https://arxiv.org/html/2610.01566v1)
- Results: Bayes Elo in 9x9 Go after 34M training frames, 5 seeds. I_opt's mean Elo is 107.8 above the GumbelAlphaZero baseline without a Q-head, and 277 Elo above it with a cheap action-value (Q_φ) head. The baseline itself gets worse when given a Q_φ head. In a fixed-network comparison across search budgets M (9x9 Go and chess), GumbelMCTS + I_opt + Q_φ had the highest playing strength of all GumbelMCTS and PUCT variants tested, at every budget. — [arXiv 2610.01566 (HTML)](https://arxiv.org/html/2610.01566v1)
- Caveat stated by the authors: across most budgets I_opt matches or beats I_reg, "however, this does not hold for small values of M = 8, 24". At those budgets Sequential Halving's divisibility constraints force K = 4 (M = 8) and K = 8 (M = 24) considered actions; K is capped at 16 elsewhere. The root Gumbel scale was 0 in evaluation. One hyperparameter set was used for all agents. The board-game experiments cite Pgx. — [arXiv 2610.01566 (HTML)](https://arxiv.org/html/2610.01566v1)
- How it applies to the deckbuilder bot: if the combat MCTS moves to Gumbel-style root search, adding a per-action Q head (card × target, end-turn) to the value net is cheap and was the biggest lever here. The uncertainty-aware target could replace completed-Q softmax targets. Benefits at the user's likely 8–32 simulation budgets are not established, so A/B it at the deployed budget.

**Robust Planning in Stochastic Environments via Selective Adversarial Interventions ("Robust Stochastic Zero", RSZ)** (rating: Medium)
- Authors anonymous (ICLR 2027 submission under review). OpenReview created 2026-09-17, public 2026-10-03. No arXiv version found by title search. — [OpenReview AYLHx1LMH4](https://openreview.net/forum?id=AYLHx1LMH4)
- Notes that Stochastic MuZero and Stochastic AlphaZero are state of the art for planning in stochastic environments because they model stochasticity with afterstates and chance events, and that their expectation-based training ignores rare but consequential chance outcomes. RSZ extends Stochastic AlphaZero with robust adversarial RL: an adversary intervenes only at the most critical afterstates. On 2048, Tetris Block Puzzle and Server Allocation it improves over the baseline while intervening in only 0.01% of events, and stays comparable when no interventions are applied. — [OpenReview AYLHx1LMH4](https://openreview.net/forum?id=AYLHx1LMH4)
- How it applies: 2048 and Tetris-style puzzles are single-player games with random spawns, structurally close to shuffled draws. This supports the afterstate + chance-node formulation (Stochastic AlphaZero over the exact simulator) for combats. Selective adversarial draws are a possible way to harden the policy against rare lethal draw sequences, which matter because one death ends a run. There is no Gumbel component and no numbers beyond the abstract. Medium.

**Graph-Based Stochastic Power-UCT (GS-Power-UCT)** (rating: Medium)
- Tung Tran, Viet Bao Mai, Hoang Ta, Tuan Dam. arXiv v1 2026-09-17. NeurIPS 2026 camera-ready. — [arXiv 2609.19956](https://arxiv.org/abs/2609.19956)
- Shares states reached at the same planning depth, with separate values per depth, in general stochastic MDPs. Root estimate converges at O(n^-1/2), matching tree-based Stochastic-Power-UCT while reusing samples. A full-state variant with an adaptive horizon (F+) converges to V*(s0). Improved sample efficiency on stochastic planning benchmarks. — [arXiv 2609.19956](https://arxiv.org/abs/2609.19956)
- A related withdrawn ICLR 2027 submission by an overlapping author group adds an effective-resistance exploration bonus for Monte-Carlo graph search and keeps the O(n^-1/2) rate. — [OpenReview h0Akv5q2fy](https://openreview.net/forum?id=h0Akv5q2fy)
- How it applies: card combats have many transpositions (playing independent cards A then B equals B then A) on top of draw chance nodes. Depth-indexed transposition sharing could save simulations. There is no neural-network or AlphaZero integration, so treat it as a tree-structure idea, not a training recipe.

**Search-Tree Scaling in Parallel Monte Carlo Tree Search** (rating: Low-Medium)
- Scott Cheng, Meng-Yu Tsai, Ding-Yong Hong, Mahmut Kandemir. NeurIPS 2026 poster. OpenReview pdate 2026-09-24, public 2026-11-18. No arXiv version found by title search. — [OpenReview jsFzBHaEg4](https://openreview.net/forum?id=jsFzBHaEg4)
- Under the MuZero pUCT exploration formula, the optimal-path depth grows as Θ(√n/log n) for n simulations. Tree-parallel MCTS keeps this order when the thread count T = o(√n), but large parallelism drops depth growth to Θ(n/T). In Go, each doubling of threads lowers the best exploration coefficient by about 0.19. — [OpenReview jsFzBHaEg4](https://openreview.net/forum?id=jsFzBHaEg4)
- How it applies: if the Rust MCTS uses tree-parallel or virtual-loss batching for network evaluation, re-tune c_puct whenever thread or batch counts change.

**Is Monte Carlo Tree Search Just Every-Visit Monte Carlo Control?** (rating: Low)
- Xianyi Wu, arXiv v1 2026-08-28. Expository note arguing that MCTS's four stages reduce to trajectory sampling plus every-visit MC updating. — [arXiv 2608.27985](https://arxiv.org/abs/2608.27985)

### Inferences
- For the user's 5–30 action, low-budget regime, the strongest new evidence is that GumbelMCTS targets improve when action-specific Q predictions and their uncertainty are used. Since the gain was weaker at M = 8–24, Gumbel's well-known small-budget advantage (from the 2022 original) is not shown to grow further at those budgets.
- Chance-node handling in the AlphaZero family still means "Stochastic AlphaZero/MuZero with afterstates". With an exact simulator, the user can enumerate or sample draw outcomes at chance nodes directly, without the learned chance codes Stochastic MuZero needs.

### Gaps
- No in-window paper found on Gumbel Stochastic MuZero, Sequential Halving variants for tree search, or new policy-improvement guarantees for Gumbel at 2–32 simulations. Sequential-halving hits on arXiv were A/B-testing or bandit papers ([2612.18521](https://arxiv.org/abs/2612.18521), [2610.20997](https://arxiv.org/abs/2610.20997)), not tree search.
- RSZ and Search-Tree Scaling have no arXiv versions. RSZ authors are anonymous, and their exact numeric gains are not in the abstract. The OpenReview PDFs were behind a challenge page and were not read.
- Arxiv search used abstracts, titles and comments only, so a paper that mentions Gumbel MuZero only in its body would be missed.

## Q2. Search-based policy improvement for training vs PPO; hybrids (MCTS targets as auxiliary or KL regulariser; MCTS as regularised policy optimisation)

### Takeaway
Several in-window papers address this question, though none in a deckbuilder setting. Regularised-MCTS theory says near-uniform root sampling is a near-optimal way to estimate regularised targets. One tree-search + PPO hybrid (OPTS-TTPO) beats PPO at matched budgets. A forward-KL anchor to the MCTS prior beats an entropy bonus when RL-fine-tuning a search-distilled policy. A matched-budget study in theorem proving finds expert iteration and policy-gradient RL roughly tied, with the value model driving about 30% of gains. Card-game and drafting papers show that decision-time search over policy and value nets adds large gains. When the value net is learned, search also exploits its errors off-distribution.

### Cited Findings
**Recommender regret for improving regularised RL estimation with bandits and MCTS** (rating: Medium)
- Danilo Vucetic, Alexandre Larouche, Mohammad Pedramfar, Audrey Durand, Gauthier Gidel. arXiv v1 2026-10-23. — [arXiv 2610.32910](https://arxiv.org/abs/2610.32910)
- Treats bandit- or search-based estimate generation for regularised RL (policy, value or Q targets from MCTS or one-step lookahead) as a recommendation process. Defines regulariser-aware recommender regrets with lower bounds, and proves that simple uniform sampling attains them. Unifies bandit and search target improvement as "recommender MCTS". Across synthetic trees, arcade games (OCTAX) and scientific discovery tasks, recommenders often converge targets faster and improve downstream performance. — [arXiv 2610.32910](https://arxiv.org/abs/2610.32910)
- Details: "uniform sampling achieves the tightest bounds of the algorithms analysed". Uniform sampling often beats UCT and greedier sampling (E3W) in tree settings. In OCTAX, regularised MCTS clearly improves a PQN baseline as simulations grow, and E3W often beats uniform sampling at low simulation counts. Scientific-task budgets were 1024 simulations (AMP/UTR) and 32 (GFP). In the partial results table we saw, some regularised-search variants scored below the no-search baseline on these tasks. — [arXiv 2610.32910 (HTML)](https://arxiv.org/html/2610.32910v1)
- How it applies: when MCTS generates training targets rather than acting, spreading root simulations across the 5–30 legal actions (as Gumbel's Sequential Halving and completed-Q partly do) may give better regularised targets than UCT-style concentration. At very low budgets a greedier allocation may be better, so the right choice depends on the budget.

**OPTS-TTPO: Enhancing Finite-Sample Policy-Gradient Learning with Tree Search** (rating: Medium)
- Junyu Lu, Shichao Weng, Zhiqiang Wang, et al. (13 authors). arXiv v1 2026-09-30. — [arXiv 2609.40035](https://arxiv.org/abs/2609.40035)
- On-Policy Parallel Tree Search (OPTS) branches new suffixes from visited states using the current policy. Tree Trajectory Policy Optimization (TTPO) is a PPO-style update on tree trajectories that needs no action-distribution correction. A "Branch Aggregation Lemma" shows that branch-weighted tree statistics recover chain expectations. Under deterministic dynamics with exact values, search-policy return improves monotonically with budget. TTPG's gradient bias stays near the no-branching level, while naive PG bias grows from 0.1251 to 0.4884. — [arXiv 2609.40035](https://arxiv.org/abs/2609.40035)
- Results at matched budgets: up to 28.6% better MuJoCo tail returns than PPO, a 34–22–1 win-loss-tie record against PPO on Atari-57, and better avg@32/pass@32 than PPO on four Qwen3 models. Stochastic environments use mean-backup TreeGAE, deterministic ones max-backup. — [arXiv 2609.40035](https://arxiv.org/abs/2609.40035); [HTML](https://arxiv.org/html/2609.40035v1)
- How it applies: the exact Rust simulator can clone states, so the PPO run-level policy could branch rollouts from promising mid-run states (before elites or bosses) to cover rare high-return paths, using mean backup because of chance. This is a concrete "search inside PPO" recipe that keeps PPO and ONNX serving unchanged.

**Beyond Search-Imitation: Prior-Directed Exploration for Searchless Chess** (rating: Medium)
- Szymon Miłosz, Piotr Duch, Szymon Grabowski. arXiv v1 2026-08-27. — [arXiv 2608.27757](https://arxiv.org/abs/2608.27757)
- Fine-tunes Lc0's searchless Chessformer, which was distilled from MCTS visit counts, with self-play RL. The usual entropy bonus (reverse KL to uniform) is replaced by a forward, mass-covering KL toward the network's own MCTS prior, plus an entropy-adaptive temperature driven by value uncertainty. Puzzle accuracy rose 93.9% → 94.9% and mate-in-four 77% → 81% while searchless strength held at or slightly above the base. A puzzles-only fine-tune had the largest tactical gains but lost about 260 Elo. Without a regulariser, self-play collapsed onto a single line. Forward KL topped the ladder, statistically tied with a reverse-KL anchor. — [arXiv 2608.27757](https://arxiv.org/abs/2608.27757)
- How it applies: if combat-MCTS policies are distilled into a fast net and then improved with PPO, anchor to the search-distilled prior with a forward KL rather than an entropy bonus. Measure full-run win rate, not tactical sub-metrics, which dissociated from strength here.

**Training a 4B Lean Prover with Search and Reinforcement Learning: A Matched-Budget Comparison of Expert Iteration and GRPO** (rating: Low-Medium)
- Bertil Braun. arXiv v1 2026-12-05. — [arXiv 2612.08936](https://arxiv.org/abs/2612.08936)
- A best-first-search prover with a 4B policy and 2B value model, trained on its own search trees, went from 36% to 62% of 2,000 held-out problems. At equal generated-token budgets, expert iteration and the best step-level GRPO reward solved nearly the same number; GRPO was 3.5 points ahead at half budget. The trained value model accounted for about 30% of the first run's gain. A cheap training-time evaluation ranked recipes wrongly. All comparisons are single runs. — [arXiv 2612.08936](https://arxiv.org/abs/2612.08936)
- How it applies: this is weak cross-domain evidence that imitating search (ExIt/AlphaZero-style targets) and policy-gradient RL end up similar at matched compute, and that value-model quality is a major lever. It also warns against cheap proxy evaluations.

**Searching Beyond the Data: Value-Function Exploitation and the Cost of Staying on Support in MOBA Drafting** (rating: Medium)
- Max Segan, Ernest Pysher, James Frankel, Hod Lipson. arXiv v1 2026-11-27. — [arXiv 2611.38323](https://arxiv.org/abs/2611.38323)
- MCTS over a learned win-probability model (from 1.94M logged drafts) leaves the data: 63% of its teams contain a three-hero combination that humans played together fewer than 25 times, against 5% of human teams. On 260,539 later games, the model was no more wrong on rare teams, but showed a winner's curse of about 1.4 points on the teams it likes most. In simulated worlds, value errors cost the search 1.6 points, while blocking rare teams at play time cost 2.2–2.7. Training the search prior under the same floor cut the floor's cost from 2.6 to 1.1 points, and prior plus floor kept 99.7% of teams on support with no detected loss. — [arXiv 2611.38323](https://arxiv.org/abs/2611.38323)
- How it applies: this maps directly to run-level decisions (card rewards, shop, deck building) if the user searches over a learned value or ranker net. Expect search to find ranker errors on unusual decks. The paper's remedy is a support floor combined with a prior trained under that floor.

**Unsound Search with Policy and Value Networks in Legends of Code and Magic** (rating: Medium)
- Dustin Rubin. arXiv v1 2026-09-06. — [arXiv 2609.06816](https://arxiv.org/abs/2609.06816)
- In a two-player collectible card game with 2^101 belief states, perfect-information Monte Carlo (PIMC) search over sampled worlds, with a policy and value net initialised by imitation learning, beat the no-search champion ByteRL with a 51.35% win rate (95% CI 50.37–52.33) over 10,000 pre-registered games. Without search the same agent scored 26.8%, so search added +24.6 points. The searching agent also resisted a best-response attack better than ByteRL. — [arXiv 2609.06816](https://arxiv.org/abs/2609.06816)
- How it applies: this is the clearest in-window evidence that decision-time search on top of policy and value nets strongly beats network-only play in a card game with stochastic draws. For a single-player game, determinizing the draw order causes strategy-fusion (clairvoyance) bias. With the exact simulator, chance nodes avoid it.

**Engineering Efficient Self-Play Chess: Search, Replay, and Throughput Under Limited Compute** (rating: Medium)
- Bertil Braun. arXiv v1 2026-09-27. Code, models and demo are public. — [arXiv 2609.37447](https://arxiv.org/abs/2609.37447)
- An AlphaZero-style loop trained from scratch on one 8-GPU node for 2.5 days: a 6.32M-parameter model reaches 3,251 benchmark Elo [3,206–3,297] at 100,000 searches per move against a fixed-node Stockfish 13 ladder, from about 3.25M games, about 100B simulations and 836.6M training presentations. It studies search allocation, replay and restart-state selection, policy representation, progressive model sizing, quantized inference and throughput, and documents failed alternatives. — [arXiv 2609.37447](https://arxiv.org/abs/2609.37447)
- Details: the root visit distribution is the policy target. Our keyword scan of the HTML found no mention of Gumbel. A transferred split-budget recipe (a quarter of moves searched to 600 visits, the rest to 150) spent 42.9% of nominal search work on cheap moves excluded as primary training rows, without showing a compensating benefit. Replay mixes uniform sampling with priority for positions where search changed the network's move probabilities most. — [arXiv 2609.37447 (HTML)](https://arxiv.org/html/2609.37447v1)
- How it applies: practical recipes for an MCTS-target training loop: replay prioritised by search-prior disagreement, skepticism about split-budget "cheap move" schemes, and quantized inference.

**When Search Teaches Style: Causal Internalization of Tactical Priors in AlphaZero** (rating: Low-Medium)
- Authors anonymous (ICLR 2027 submission). Public 2026-10-03. — [OpenReview PQjuM8d2S8](https://openreview.net/forum?id=PQjuM8d2S8)
- Switches a root tactical prior on or off separately at training and evaluation. With the prior removed at test time, the network still responds to forced defences more often than without training-time priors: Gomoku 13.8% → 26.3%, Go 0.6% → 33.8%. Re-enabling the prior restores nearly 100%, leaving dependence gaps of 73.7 and 65.8 points. Internalised gains are +17.3 points in distribution but only +1.3 on structurally novel positions. — [OpenReview PQjuM8d2S8](https://openreview.net/forum?id=PQjuM8d2S8)
- How it applies: hand-coded heuristics injected into MCTS during training are only partly absorbed by the net. Keep search, or the heuristic, at inference if it matters.

### Inferences
- Taken together, these papers suggest that for the user's PPO run policy the cheapest hybrids are (a) branch rollouts from saved simulator states (OPTS-TTPO-style), and (b) a forward-KL anchor to an MCTS-distilled prior. Replacing PPO with AlphaZero-style targets has no in-window head-to-head evidence in a stochastic single-player game. The Lean study suggests outcomes at matched compute may be similar.
- For run-level search over learned rankers, the MOBA drafting result is the most transferable warning: unconstrained search over a learned value exploits its errors.

### Gaps
- No in-window paper directly compares AlphaZero/Gumbel-style training with PPO in a stochastic single-player game, or uses MCTS targets as a PPO auxiliary loss on a card game.
- The OPTS-TTPO and recommender-regret claims rest on Atari, MuJoCo, LLM and arcade benchmarks. Transfer to 5–30-action card combats is untested.

## Q3. EfficientZero / Sampled MuZero / MuZero Unplugged / LightZero successors, incl. when the true simulator is available

### Takeaway
There were essentially no new EfficientZero, Sampled MuZero, MuZero Unplugged or LightZero papers on arXiv in the window. An all-fields arXiv query for MuZero, AlphaZero, EfficientZero and LightZero returned only 7 in-window papers, none of them EfficientZero or LightZero successors. The only learned-model item found is an OpenReview-only submission that adds a learned "where to search" selector to EfficientZero. For a true-simulator setting, the relevant new work is planning with exact or stochastic models (Stochastic AlphaZero, RSZ, GS-Power-UCT), not learned dynamics.

### Cited Findings
- The arXiv all-fields query (MuZero OR AlphaZero OR EfficientZero OR LightZero OR "Gumbel AlphaZero", 2026-08-17..2026-12-17) returned 7 papers: SuperZero, RadonBench, Engineering Efficient Self-Play Chess, Self-Play Search Distillation for LLM Reasoning, Searching for Primes, Approximate Value Iteration in Self-Play (already found), and Beyond Search-Imitation. — [arXiv API query results, e.g. 2609.37447](https://arxiv.org/abs/2609.37447)
- **Learning Where to Search: Subtree Exploration in Tree-Search (LASER)** (rating: Low). Anonymous ICLR 2027 submission, public 2026-10-03. A GNN picks which node of the current tree to expand next with a bounded local MCTS, trained from action-level supervision. It beats standard MCTS on Sokoban and sliding puzzles at matched budgets, and integrated into EfficientZero it improves aggregate Atari 100k performance over baseline search. — [OpenReview dT8MlS2ZkQ](https://openreview.net/forum?id=dT8MlS2ZkQ)
- **Belief Embedding Tree Search (BETS)** (rating: Low). Christopher Solinas, Radovan Haluška, Martin Schmid, Michael Buro, Nathan R. Sturtevant, Michael Bowling. arXiv v1 2026-10-10. A POMDP Monte Carlo planner that represents node beliefs with learned generative distribution embeddings, trained alongside policy and value nets. It is competitive or leading on all six RockSample, LightDark and PocMan configurations against BetaZero and three non-learned planners. — [arXiv 2610.15046](https://arxiv.org/abs/2610.15046)
  - How it applies: the deckbuilder's hidden information is mostly draw order over a known multiset, which an exact simulator can sample cheaply, so learned beliefs are unlikely to be needed. Low.
- **Self-Play Search Distillation for LLM Reasoning** (Low, out of scope for the bot). Molfetta et al., arXiv v1 2026-09-25. Turns MuZero-like self-play search records into chains of thought: Qwen3-4B-Base math mean 24.1 → 36.6. — [arXiv 2609.30936](https://arxiv.org/abs/2609.30936)
- **SuperZero** (Low). Zamiul Rashid, arXiv v1 2026-11-27. Single-GPU AlphaZero for Ultimate Tic-Tac-Toe, with lost games searched a second time. The paper notes that repeating one evaluation changed 2 of 10 championship results, a warning about evaluation noise in small runs. — [arXiv 2612.11802](https://arxiv.org/abs/2612.11802)

### Inferences
- With an exact Rust simulator, nothing in the window argues for learned dynamics (MuZero, EfficientZero) over AlphaZero / Stochastic AlphaZero planning on the true model. The learned-model line was quiet in this window.

### Gaps
- Could not check LightZero or EfficientZero GitHub activity (see Q4). Papers released only on conference sites other than OpenReview (AAAI 2027, CoG 2026 proceedings, ICGA Journal) were not swept.
- "Causality-Inspired Object-Centric Models for Planning with MCTS" (ICLR 2027 submission wBSPpM8ODR) matched a MuZero search but its abstract was not reviewed.

## Q4. Open-source implementations or benchmarks released in the window (mctx, LightZero, Pgx, OpenSpiel)

### Takeaway
No in-window releases were found for mctx, Pgx or LightZero on PyPI. OpenSpiel's latest PyPI release (2.0.2) is dated 12 Aug 2026, five days before the window. Several in-window papers ship code: the self-play chess engine with models, and the Lean prover.

### Cited Findings
- PyPI release dates (pypi.org JSON API, queried 2026-12-17): mctx latest 0.0.71 on 2026-06-15 (previous 0.0.6 on 2025-09-02); Pgx latest 2.6.0 on 2025-03-06; LightZero latest 0.2.0 on 2025-04-09; open_spiel 2.0.2 on 2026-08-12, 2.0.1 on 2026-07-17, 2.0 on 2026-07-14. — [PyPI mctx](https://pypi.org/project/mctx/); [PyPI pgx](https://pypi.org/project/pgx/); [PyPI LightZero](https://pypi.org/project/LightZero/); [PyPI open_spiel](https://pypi.org/project/open_spiel/)
- In-window paper code: Engineering Efficient Self-Play Chess (GitHub BertilBraun/Advanced-Techniques-in-Chess-Engines, models on Hugging Face) — [arXiv 2609.37447](https://arxiv.org/abs/2609.37447). Lean prover (GitHub BertilBraun/LLM-Search-Lean-Proofs) — [arXiv 2612.08936](https://arxiv.org/abs/2612.08936). GEAR, a planner-actor alignment method for model-based RL with a NeurIPS 2026 code release (continuous control, low relevance) — [arXiv 2612.04799](https://arxiv.org/abs/2612.04799).
- "Towards Optimal Policy Improvement" runs its GumbelAlphaZero board-game experiments with Pgx as the simulator (cited in its appendix E.2.3). — [arXiv 2610.01566 (HTML)](https://arxiv.org/html/2610.01566v1)

### Inferences
- The JAX-side Gumbel tooling (mctx, Pgx) looks stable or dormant in this window. A Rust reimplementation of Gumbel root search (Sequential Halving plus completed-Q) remains the practical route for the user.

### Gaps
- GitHub API access to google-deepmind/mctx, opendilab/LightZero, sotetsuk/pgx and google-deepmind/open_spiel was refused in this session (HTTP 403), so commit and tag activity in the window is unverified. Unreleased commits may exist.

## Notes on excluded or out-of-window items, and updates to already-found papers
(Placed here for the report writer. These are not additional key questions.)

### Takeaway
Some apparently relevant items fail the date window or are adjacent rather than in scope.

### Cited Findings
- **Particle Monte Carlo Tree Search** (GPU batch-parallel MCTS that keeps a policy-improvement interpretation; Chess, Go, Gardner Chess, Brax, Sokoban) is OUT of window: arXiv v1 was 2026-05-09, now at v4, and it is also an ICLR 2027 submission. — [arXiv 2605.08982](https://arxiv.org/abs/2605.08982); [OpenReview pJo8TmWdVm](https://openreview.net/forum?id=pJo8TmWdVm)
- **Power Mean Estimation in Stochastic Continuous MCTS** has arXiv v1 dated 2026-09-06, but its comment says it was published at ICML 2025, so it is not new work. Continuous actions, low relevance. — [arXiv 2609.06489](https://arxiv.org/abs/2609.06489)
- Robust-MCTS papers (CAR-MCTS [2610.15461](https://arxiv.org/abs/2610.15461); Robust Power-UCT [2609.18599](https://arxiv.org/abs/2609.18599)) target simulator mismatch, which an exact simulator removes. Low.
- Adjacent card and stochastic-game RL papers in the window, not Gumbel or AlphaZero family and likely covered by other researchers:
  - Balatro RL, with a Rust simulator and a two-policy PPO split into blind and shop policies, plateauing at mean max ante 3 of 8 — [2610.39049](https://arxiv.org/abs/2610.39049)
  - Skat PPO with a search player as teacher — [2612.10070](https://arxiv.org/abs/2612.10070)
  - Alpha-Kitten league self-play — [2611.40291](https://arxiv.org/abs/2611.40291)
  - Tales of Tribute transformer RL — [2612.18784](https://arxiv.org/abs/2612.18784)
  - PokaiTrainer, Student-of-Games equilibrium search for Pokémon VGC, with a Rust engine that enumerates outcome distributions — [2608.29197](https://arxiv.org/abs/2608.29197)
  - "GAE Falls Short in Imperfect-Information Self-Play RL" (Fan & Farina, NeurIPS 2026), a PPO variant with an Expected-SARSA(λ) advantage — [OpenReview FCbPPpvjv6](https://openreview.net/forum?id=FCbPPpvjv6)
- Updates on already-found papers: Iterative Gumbel Planning for Continuous Control is listed as a NeurIPS 2026 poster — [OpenReview gxzYBTetUi](https://openreview.net/forum?id=gxzYBTetUi). "The Surprising Effectiveness of Approximate Value Iteration in Self-Play" shows as "Submitted to NeurIPS 2026" (no acceptance listing) and is an ICLR 2027 submission — [OpenReview a3QffHWDuN](https://openreview.net/forum?id=a3QffHWDuN).

### Inferences
- Particle MCTS would be worth reading for batched GPU search despite being out of window.

### Gaps
- Semantic Scholar searches were rate-limited (HTTP 429) and contributed nothing, so cross-checking against a second index was not possible.
