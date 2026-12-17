# Fix the critic, keep the search

Apart from your own game, the only paper in the window (17 Aug – 17 Dec 2026) on a single-player roguelike deckbuilder is a Balatro PPO agent, and it stalls at ante 3 of 8. What the window does offer is a set of results that drop into the stack you already have. The highest-leverage ones target the PPO critic, not the policy loss. Giving a training-only critic the environment's identity raised Procgen unseen-level return by **40.8%**. Critics trained on a terminal-only reward go flat within a trajectory, and fixing that added **+8.0 points over PPO at 4B and +2.0 at 8B** (SP³O). A drop-in replacement for the clipped surrogate, LOCAL, lifted Procgen IQM from **26.00 to 42.48**.

For combat search, three results point the same way:
- **Keep chance nodes closed-loop.** Open-loop MCTS was far worse than closed-loop in eight stochastic games, and best-first Unbounded Expectiminimax beat every MCTS variant.
- **Keep search on top of the nets.** In Legends of Code and Magic, search added **+24.6 points** over the same nets played without it.
- **Put the policy at the root.** A Pokémon search agent got **9.8 pp** from a behaviour model used as root prior against 3.8 pp inside the tree, while each doubling of the search budget bought only **0.59 pp**.

The Gumbel/MuZero family moved once. An uncertainty-aware improvement operator plus a per-action Q head gained **+108 / +277 Elo** over Gumbel AlphaZero in 9×9 Go, but not at 8–24 simulations. Nothing new appeared on Stochastic or Gumbel MuZero.

**PufferLib 5.0** (13 Sep) is now a ~10k-line C/CUDA trainer: training is GPU-only and there is no Python environment path. A Rust engine therefore needs a C ABI shim or a different trainer. Its algorithm changes are simplifications with no published ablations; what carries over to your own trainer is Muon, replay-ratio sweeps, MinGRU trunks and cost-aware sweeps.

The LLM papers agree on two uses. Offline, LLMs can evolve search code and act as judges trained on branch-and-replay labels. For the advisor, code should decide and the LLM should only phrase the advice.

**Reading guide.**
- **Ratings** are for your stack. **High** means worth an experiment soon, **Medium** an idea worth borrowing or a useful caution, **Low** background.
- **Results versus inferences.** In each entry, *Paper* reports what the authors measured and *Apply (inference)* is my reading of what it means for your bot. Except for Balatro, none of these papers tested a deckbuilder.
- **Verification.** All arXiv entries were checked against arXiv on 17 Dec 2026, using the abs page or API record, plus the HTML full text for most headline numbers. v1 dates come from the arXiv submission history, not the ID prefix, which can mislead: 2609.18996 has v1 17 Jul 2026.
- **Tags.**
  - *[abstract-level]*: only the abstract was read.
  - *[OpenReview-only]*: an anonymous ICLR 2027 submission, or a paper with no arXiv version.
  - *[listing-only]*: only the title, authors and track were confirmed, on the [CoG 2026 accepted-papers page](https://cog2026.org/acceptedpapers).

## Fifteen experiments to run first

| # | Paper | Area | What to try |
|---|---|---|---|
| 1 | [Shared Actors Need Not Share Critics](https://arxiv.org/abs/2608.26481) — High | PPO critic | Condition the training-only critic on character, ascension and act. Then add hidden state the actor never sees: draw order and upcoming reward/event pools. The ONNX actor does not change. |
| 2 | [SP³O](https://arxiv.org/abs/2609.18708) + [PAC](https://arxiv.org/abs/2612.10857) — High | PPO critic | Plot V along runs against Monte Carlo (MC) rollouts from the engine. If V is flat, put the value loss on a few spaced states per run. Also try a bounded or binary cross-entropy (BCE) P(win) head with a proximal critic term. |
| 3 | [LOCAL](https://arxiv.org/abs/2612.04462) — High | PPO actor loss | A/B the clipped surrogate against centred logit regression over legal actions, keeping GAE and the critic fixed. |
| 4 | [Adaptive Expert Guidance](https://arxiv.org/abs/2610.06019) — High | Exploration | Hand whole combats or floors to MCTS or heuristic bots, with a learned share that decays to zero. Update the learner only on its own blocks. |
| 5 | [Unbounded Expectiminimax](https://arxiv.org/abs/2611.24486) — High | Combat search | Race best-first expectimax with exact chance averaging and proven-lethal "completion" against your MCTS at a matched budget. Never use open-loop chance. |
| 6 | [When Better Models Play Worse](https://arxiv.org/abs/2612.08749) + [LoCM unsound search](https://arxiv.org/abs/2609.06816) — High | Search + nets | Keep search at inference and use the PPO policy as the root prior. Judge each new net in its deployed role and budget, not by held-out loss. Audit training features for post-decision leakage. |
| 7 | [Towards Optimal Policy Improvement](https://arxiv.org/abs/2610.01566) — High | Gumbel | If you use Gumbel root search, add a per-action Q head and I_opt targets. A/B at your real simulation count. |
| 8 | [Distributional MCTS (CATSO/PATSO)](https://arxiv.org/abs/2610.23565) — High | Combat search | For elites, bosses and low-HP states, select moves by the CVaR of end-of-combat HP over draws, not the mean. |
| 9 | [Searching Beyond the Data](https://arxiv.org/abs/2611.38323) — Medium-High | Run-level search | Expect a winner's curse on top-ranked card rewards and shop picks. Recalibrate them on fresh rollouts or add a support floor. |
| 10 | [Rome Wasn't Built in One Turn](https://arxiv.org/abs/2610.41264) — High | Reward design | Label same-seed branch pairs (pick A vs B) by downstream win rate. Train a pairwise evaluator on them and anneal from the sparse reward to its dense signal. |
| 11 | [Training Stability under Adaptive Curricula](https://arxiv.org/abs/2611.08787) — High | Curricula | Log parameter norm, value–outcome rank correlation and feature rank. Try weight clipping plus HL-Gauss when training stalls. |
| 12 | [RL scaling laws](https://arxiv.org/abs/2610.33420) — High | Training budget | Rate checkpoints by Elo on a fixed seed panel. Fit learning-rate × batch-size power laws at small compute before scaling up. |
| 13 | [DraftFM](https://arxiv.org/abs/2608.19568) — High | Card ranker | Add structured card features and rules-text embeddings to the card encoder. Train the ranker as a softmax over the offered options. |
| 14 | [Balatro RL](https://arxiv.org/abs/2610.39049) — High | Closest analogue | Use your mod to state-diff the Rust engine against the live client automatically. Treat their ante-3-of-8 plateau as the published bar. |
| 15 | [TactiNavi](https://arxiv.org/abs/2611.04772) + [SGC](https://arxiv.org/abs/2609.27606) — High | Advisor mod | Compute the advice and its preconditions in code from engine and MCTS state. Let the LLM only phrase it, and check its claims against engine traces. |

## Combat search: closed-loop chance nodes and a strong root prior beat more simulations

Three independent results point the same way:
- In eight stochastic board games, best-first expectimax with exact chance backups beat every MCTS variant, and open-loop MCTS did far worse than closed-loop.
- A Pokémon search agent gained more from where its models sat (as root prior) than from up to 80× more search.
- In LoCM, search on top of policy and value nets was worth +24.6 points.

All three come from two-player games. Transferring them to single-player combats is my inference, but they agree on the direction. Branch-and-Commit adds a caveat on how to score any of this in the simulator.

**Study and Improvement of Search Algorithms in Stochastic Perfect-Information Games (Unbounded Expectiminimax)** · Quentin Cohen-Solal, Tristan Cazenave · [arXiv 2611.24486](https://arxiv.org/abs/2611.24486) · v1 18 Nov 2026 · **High**

*Paper:* The paper generalises best-first Unbounded Minimax, with "safe decision" and "completion" (propagating proven values), to two-player zero-sum stochastic games. Each iteration extends the current best line, samples one successor per chance node and keeps exact expectiminimax backups. The test set is 8 games: Azul, Kingdomino, Mighty Duel Kingdomino, Can't Stop, Backgammon, EinStein würfelt nicht!, Shogun and Martian Dice. Each method uses 30 learned evaluation functions and plays 1,800 matches per game against an Expectiminimax-with-child-batching reference.
- **Scores at 10 s/move:** Unbounded Expectiminimax with Completion **6.77** (95% CI 5.61–7.93); Expectiminimax+Completion −0.99; MCTS with a heuristic −7.24; open-loop MCTS_h −19.3; plain MCTS −55.73 ([HTML](https://arxiv.org/html/2611.24486v1)).
- **Open-loop versus closed-loop:** open-loop did much worse at both budgets: −19.3 vs −7.24 at 10 s, and −24.47 vs −11.09 at 1 s.
- **Completion:** it improved results by about 8% overall and strongly helped UE in Azul, but had no measurable effect in Backgammon, Martian Dice or EinStein.

*Apply (inference):* A combat is a single-player expectimax tree. Plays within a turn are mostly deterministic; chance enters at draws, random targets and enemy-intent RNG. With your value net as the evaluator, this is a cheap second combat searcher to race against your MCTS at matched node budgets. "Completion" maps onto proven-lethal and proven-death detection. The open-loop result is the strongest in-window argument against fixed-seed or open-loop rollouts, which let the search see the shuffled draw order.

**When Better Models Play Worse: Investigating Model Accuracy, Placement, and Search Effort in Competitive Pokémon Search Agents** · S M Abdulla Al Mamun, Mohd. Ruhul Ameen, Akif Islam · [arXiv 2612.08749](https://arxiv.org/abs/2612.08749) · v1 5 Dec 2026 · **High** · *[abstract-level]*

*Paper:* The agent combines belief tracking with tree search in a stochastic, hidden-information game and reached the top 500 on seven ladders. Learned models serve as root prior, in-tree player model and leaf evaluator. Across 34 model interventions and 8,458 controlled games, **placement mattered more than accuracy**:
- The same behaviour model added **9.8 pp as root prior** but only 3.8 pp inside the tree.
- No same-role replacement chosen by offline metrics produced a detectable gain.
- One replacement lost **28.0 pp** on replication, because its offline edge came from information unavailable at decision time.
- Doubling the search budget, over a range of 751 to 60,767 iterations, gave about **+0.59 pp per doubling**.

*Apply (inference):* Evaluate every new policy, value or ranker net in its deployed slot and at the deployed budget, not by held-out loss. Check training features for post-decision information such as the realised draw order or RNG state. Improve the root prior before buying more simulations.

**Unsound Search with Policy and Value Networks in Legends of Code and Magic** · Dustin Rubin · [arXiv 2609.06816](https://arxiv.org/abs/2609.06816) · v1 6 Sep 2026 · **High** · *[abstract-level]*

*Paper:* The agent's policy and value net is imitation-trained on the LoCM runner-up. At decision time it runs perfect-information Monte Carlo (PIMC, i.e. determinized) search over opponent worlds, sampled from a deck prior built from the runner-up's drafts. The author first measured three properties known to predict when PIMC's unsoundness is cheap, and found LoCM in the favourable region.
- Over 10,000 pre-registered games it beat the champion ByteRL **51.35%** (95% CI 50.37–52.33).
- Without search the same agent scored **26.8%**, so search added **+24.6 points**.
- It also resisted a published best-response attack better than ByteRL.

*Apply (inference):* This is the clearest in-window card-game evidence for keeping search at inference rather than distilling it away. Your combats do not need PIMC, because the draw distribution is exact. If you ever sample run-level futures (card offers, events, shops) for search, though, the three-property test is a cheap safety check. It is a single-author, 6-page paper, so treat the effect size as indicative.

**Beyond Expected Values: Risk-Sensitive Planning with Distributional Monte-Carlo Tree Search** · Quynh Trinh, Trung Nguyen, Nam Nguyen, Tuan Dam · [arXiv 2610.23565](https://arxiv.org/abs/2610.23565) · v1 16 Oct 2026 · NeurIPS 2026 · **High**

*Paper:* The method stores return distributions, not means, on Q-edges. CATSO uses categorical atoms with Dirichlet Thompson sampling plus a polynomial optimism bonus and selects on CVaR; PATSO uses adaptive particles. The authors prove an O(n^-1/2) bound on root-value error. On Autonomous Vehicle, Risky Shortcut Gridworld and Guarded Maze it gives better lower-tail returns and fewer catastrophes where risk-sensitive and mean-optimal behaviour diverge.

*Apply (inference):* A run ends at the first death, so a combat line with slightly better mean HP but a fat tail of deaths over draw orders is worse. Select by CVaR or a low quantile of end-of-combat HP for elites, bosses and low-HP states. This needs a value head that predicts quantiles; no paper here tested that setup.

**Branch-and-Commit for Frozen RL Agents: When and Where to Spend Test-Time Compute** · Sahar Admoni, Assaf Hallak, Yftah Ziser, Ofra Amir · [arXiv 2611.13003](https://arxiv.org/abs/2611.13003) · v1 8 Nov 2026 · **Medium** · *[abstract-level]*

*Paper:* In copyable environments, a frozen policy samples several continuations, a verifier picks one, and play commits to its endpoint.
- The gain tracks dispersion (best minus mean candidate return): **+12.8%** in Craftax-Medium, and none in low-dispersion settings.
- **Most of the gain comes from choosing among stochastic realisations of the same action**, not from choosing better actions.
- Gating branching on predicted dispersion keeps 69% of the gain with 48% of the branching calls.

*Apply (inference):* This is a measurement trap for any in-simulator lookahead, because the real game will not let you re-roll draws. Score search gains with the RNG fixed per evaluation seed, or with chance nodes that average rather than select. Spend compute only on high-dispersion decisions.

**Graph-Based Stochastic Power-UCT: Monte-Carlo Graph Search with Power Mean Estimation (GS-Power-UCT)** · Tung Tran, Viet Bao Mai, Hoang Ta, Tuan Dam · [arXiv 2609.19956](https://arxiv.org/abs/2609.19956) · v1 17 Sep 2026 · NeurIPS 2026 · **Medium** · *[abstract-level]*

*Paper:* The method shares states reached at the same planning depth in stochastic MDPs, avoiding duplicated subtrees while keeping O(n^-1/2) root convergence. Full-state sharing shares more but mixes horizons; an adaptive-horizon variant controls that bias. It is more sample-efficient than tree and graph baselines. It has no neural-network integration.

*Apply (inference):* Card plays transpose (A then B equals B then A). Key the combat transposition table on (exact Rust state hash, depth) rather than the hash alone.

**Variance Driven Exploration: A Provable and Efficient Methodology for Pure Exploration in Highly Stochastic Environments (VarDE)** · Khang Luong, Nam Nguyen et al. · [arXiv 2608.21995](https://arxiv.org/abs/2608.21995) · v1 22 Aug 2026 · ICML 2026 per the arXiv comment · **Medium**

*Paper:* VarDE allocates samples to minimise the uncertainty of the final decision, and is applied to bandits, MCTS and best-policy identification. VarDE-MCTS had the highest MC value estimates on Sailing and FrozenLake against UCT, MENTS, RENTS, TENTS, DENTS and BTS ([HTML](https://arxiv.org/html/2608.21995)). An independent review argues the guarantees hold for any linear-sampling rule ([Pith](https://pith.science/paper/2608.21995)). Because the comment names ICML 2026, a conference version may slightly predate the window.

*Apply (inference):* A move-picking bot with a fixed budget wants simple regret, not cumulative regret. Root allocation by decision variance is the principled alternative to UCB at the combat root, and it pairs naturally with sequential halving.

**PokaiTrainer: Scaling Equilibrium Search to Competitive Pokémon VGC** · Max Yu · [arXiv 2608.29197](https://arxiv.org/abs/2608.29197) · v1 29 Aug 2026 · **Medium** · *[abstract-level]*

*Paper:* A Rust battle engine enumerates a joint action's full weighted outcome distribution in one pass. It reaches about 99% parity with Pokémon Showdown, at a fraction of the cost of sampling.
- **Training:** Student-of-Games-style CFR over public belief states, with value targets harvested from every solve.
- **Policy without search:** "the network's policy alone loses even to a shallow heuristic search".
- **Live ladder:** 59% of 150 Bo3 sets, peaking at 1492 Elo.

*Apply (inference):* Where a chance node has few outcomes, have the engine return the exact weighted outcome set and back up the exact expectation. Examples are an enemy intent roll, a small random-target effect, or drawing 2 from a 3-card pile. Harvest value targets from interior search nodes, not just the root.

**Robust Planning in Stochastic Environments via Selective Adversarial Interventions ("Robust Stochastic Zero")** · anonymous (ICLR 2027 submission) · [OpenReview AYLHx1LMH4](https://openreview.net/forum?id=AYLHx1LMH4) · public 3 Oct 2026 · **Medium** · *[OpenReview-only]*

*Paper:* The method extends Stochastic AlphaZero (afterstates plus chance events) with an adversary that intervenes only at the most critical afterstates. On 2048, Tetris Block Puzzle and Server Allocation it improves on the baseline while intervening in **0.01%** of events, and stays comparable when no interventions are applied.

*Apply (inference):* 2048 and Tetris are single-player random-spawn games, the closest AlphaZero-family analogue to shuffled draws in the window. Selective adversarial draws during training are a way to harden the policy against rare lethal draw sequences.

**Test-time Reinforcement Learning in Imperfect Information Games** · Ondřej Kubíček, Viliam Lisý, Tuomas Sandholm · [arXiv 2608.30635](https://arxiv.org/abs/2608.30635) · v1 31 Aug 2026 · **Medium**

*Paper:* The method runs policy-gradient RL at test time in two-player zero-sum imperfect-information games. It adapts gadget-game safe subgame solving to RL and trains a transformer belief model jointly with the policy. It also proves that regularised policy gradient limits strategy degradation even without gadget games. Games: Goofspiel, Leduc and Battleship, where it won **>80%** against an opponent without test-time reasoning. With the strongest blueprints, the gadget slightly increased exploitability in Goofspiel and Leduc ([HTML](https://arxiv.org/html/2608.30635v1)).

*Apply (inference):* The safety machinery does not matter single-player. What transfers is running a few policy-gradient steps of the deployed policy on simulator rollouts from the current state, as an alternative to a tree when branching is wide.

**AMBI: Anytime Model-Based π-Improvement** · Richard Gao, Shane Parr, George Konidaris · [arXiv 2611.37844](https://arxiv.org/abs/2611.37844) · v1 27 Nov 2026 · **Medium**

*Paper:* At each decision, AMBI warm-starts a local actor and critic from learned priors and refines them with model-free RL on imagined rollouts (J = 8 iterations), then acts. The authors call it "competitive with TD-MPC2 on several high-dimensional continuous-control tasks" (DMC, Meta-World).

*Apply (inference):* Some run-level decisions are too long-horizon for a tree: path, card reward, shop. For those, warm-start from the PPO policy and value and run a few actor-critic updates on exact Rust rollouts from the current state. Because the method is anytime, it can scale with the advisor's latency budget.

**Lower-relevance search papers**

| Paper | arXiv · v1 | Result | Use | Rating |
|---|---|---|---|---|
| Belief Embedding Tree Search (BETS) — Solinas, Haluška et al. | [2610.15046](https://arxiv.org/abs/2610.15046) · 10 Oct | Learned belief set-embeddings in POMDP MCTS. Competitive or leading on 6 RockSample, LightDark and PocMan configurations against BetaZero. | Your draw-order belief is analytic; only the set-embedding idea for pile encoders transfers. | Low |
| Particle Belief Representations for RL under Partial Observability — Gupta, Crowe et al. | [2611.29884](https://arxiv.org/abs/2611.29884) · 23 Nov | 8 tasks. Pooling set encoders and gradient-CGF features are reliable; Set Transformer is best with pretraining. A belief that reconstructs well is not necessarily a good control input. | Design guidance for permutation-invariant pile encoders. | Low |
| Safe Subgame Resolving in Multiplayer Games — Boning Li, Longbo Huang | [2611.25981](https://arxiv.org/abs/2611.25981) · 19 Nov | Conditional safety theorem. The certificate accepts 41% (Kuhn) and 86% (Leduc) of standard updates. | Not applicable single-player. | Low |
| Search-Tree Scaling in Parallel MCTS — Scott Cheng, Meng-Yu Tsai et al. | NeurIPS 2026, [OpenReview jsFzBHaEg4](https://openreview.net/forum?id=jsFzBHaEg4) · public 18 Nov · *[OpenReview-only]* | Under pUCT, optimal-path depth grows as Θ(√n/log n). Tree parallelism keeps this if the thread count T = o(√n). In Go, each doubling of threads lowers the best exploration coefficient by about 0.19. | Re-tune c_puct whenever the thread or virtual-loss batch count changes. | Low-Medium |
| LPC-MCTS — Xuan Zhang, Zhijian Zhou et al. | [2611.22301](https://arxiv.org/abs/2611.22301) · 17 Nov | Learned pseudo-counts share exploration across equivalent branches: +3.79 on Qwen2.5-7B and +2.71 on Qwen3-4B (math). | Exact hashing already merges transpositions; learned similarity helps only for near-duplicates. | Low |
| Is MCTS Just Every-Visit MC Control? — Xianyi Wu | [2608.27985](https://arxiv.org/abs/2608.27985) · 28 Aug | Expository note. | — | Low |
| Certify the decision, not the outcome — Pelissier | [2612.02877](https://arxiv.org/abs/2612.02877) · 1 Dec | Bayesian experimental design on search graphs. | — | Low |
| Xatu — Xin Li | [2612.20094](https://arxiv.org/abs/2612.20094) · 12 Dec | One-turn robust search for Pokémon VGC. | — | Low |

## Gumbel moved once; distillation needs anchors and support floors

Direct Gumbel follow-ups were thin:
- **What appeared:** one arXiv paper changed the Gumbel policy-improvement operator, and one OpenReview-only submission extended Stochastic AlphaZero (above).
- **What did not:** nothing extended Gumbel or Stochastic MuZero.
- **Tooling:** the JAX libraries went quiet. On PyPI: mctx 0.0.71 on 15 Jun 2026, Pgx 2.6.0 in Mar 2025, LightZero 0.2.0 in Apr 2025, OpenSpiel 2.0.2 on 12 Aug 2026 ([PyPI mctx](https://pypi.org/project/mctx/); [PyPI open_spiel](https://pypi.org/project/open_spiel/)).

With an exact simulator, nothing in the window argues for learned dynamics over planning on the true model, so Gumbel root search written in Rust (Sequential Halving plus completed-Q) remains the practical path. The more useful material is on distillation and search over learned values. Anchor RL fine-tunes to the search prior. Check that search targets beat the raw policy before distilling them. Constrain search over learned values to where those values are trustworthy.

**Towards Optimal Policy Improvement** · Yaniv Oren, Viliam Vadocz et al. (10 authors) · [arXiv 2610.01566](https://arxiv.org/abs/2610.01566) · v1 1 Oct 2026 · ICLR 2027 submission · **High**

*Paper:* The paper defines optimal policy improvement under constraints. It shows that optimal improvement over a set of states is equivalent to solving an induced MDP, and derives an operator, I_opt, that is optimal when evaluation is approximate. It spells out that GumbelMCTS uses the regularised operator I_reg ∝ π·exp(Q/η) with completed-Q in three places: root improvement, Sequential Halving and in-tree selection.
- **Training run (9×9 Go, 34M frames, 5 seeds):** I_opt scored **+107.8 Bayes Elo** over Gumbel AlphaZero without a Q head, and **+277 Elo** with a cheap per-action Q head (Q_φ). The baseline itself got worse when given a Q head.
- **Fixed-network comparison:** across search budgets in 9×9 Go and chess, GumbelMCTS + I_opt + Q_φ was the strongest variant at every budget.
- **Small-budget caveat:** the authors state that I_opt does not beat I_reg at **M = 8 and 24** simulations, where Sequential Halving forces K = 4 and K = 8 ([HTML](https://arxiv.org/html/2610.01566v1)).

It also reports gains with SAC, ReBRAC and Generalized Policy Iteration.

*Apply (inference):* If combat search moves to Gumbel root search, a per-action Q head over (card × target, end turn) is the cheap lever, and I_opt replaces the completed-Q softmax target. Your likely 8–32-simulation regime is exactly where the gain is unproven, so A/B at the deployed M.

**Searching Beyond the Data: Value-Function Exploitation and the Cost of Staying on Support in MOBA Drafting** · Max Segan, Ernest Pysher, James Frankel, Hod Lipson · [arXiv 2611.38323](https://arxiv.org/abs/2611.38323) · v1 27 Nov 2026 · **Medium-High** · *[abstract-level]*

*Paper:* The authors run MCTS over a win-probability model trained on 1.94M logged Heroes of the Storm drafts.
- **Leaving the data:** 63% of the search's teams contain a three-hero combination humans played together fewer than 25 times, against 5% of human teams.
- **Real-game check:** on 260,539 later games, the model was no more wrong on rare teams, but showed a **~1.4-point winner's curse** on the teams it liked most.
- **Simulated worlds:** value errors cost the search 1.6 points, while blocking rare teams at play time cost 2.2–2.7.
- **Fix:** training the search prior under the same support floor cut the floor's cost from 2.6 to 1.1 points. Prior plus floor kept **99.7%** of teams on support with no detected loss.
- **Offline-RL alternatives:** the pessimistic methods tested either lost strength or left the data more than search did.

*Apply (inference):* This maps directly to card-reward, shop and deck-building decisions scored by your ranker or value net. Search and argmax will find the ranker's errors on unusual decks, and the top-ranked option is systematically overrated. Recalibrate top picks on fresh simulator rollouts, or train the prior under a support floor.

**Beyond Search-Imitation: Prior-Directed Exploration for Searchless Chess** · Szymon Miłosz, Piotr Duch, Szymon Grabowski · [arXiv 2608.27757](https://arxiv.org/abs/2608.27757) · v1 27 Aug 2026 · **Medium** · *[abstract-level]*

*Paper:* The authors fine-tune Lc0's searchless Chessformer, which was distilled from MCTS visit counts, with self-play RL. The entropy bonus is replaced by a forward KL toward the network's own MCTS prior, plus a temperature driven by value uncertainty.
- Puzzle accuracy rose from 93.9% to 94.9%, and mate-in-four from 77% to 81%, while searchless strength held.
- A puzzles-only fine-tune lost about **260 Elo**.
- Without a regulariser, self-play collapsed onto a single line.

*Apply (inference):* If you distil combat MCTS into a fast net and then continue with PPO, use a forward-KL anchor to the search prior instead of an entropy bonus. Judge the result by full-run win rate, because tactical sub-metrics dissociated from strength here.

**OPTS-TTPO: Enhancing Finite-Sample Policy-Gradient Learning with Tree Search** · Junyu Lu, Shichao Weng et al. (13 authors) · [arXiv 2609.40035](https://arxiv.org/abs/2609.40035) · v1 30 Sep 2026 · **Medium**

*Paper:* On-policy tree search branches new suffixes from visited states. The update is a PPO-style objective over the tree trajectories, using mean-backup TreeGAE in stochastic environments. The gradient bias stays near the no-branching level, while naive policy-gradient bias grows from 0.1251 to 0.4884. At matched budgets it gives up to **28.6%** better MuJoCo tail returns and a **34–22–1** win-loss-tie record against PPO on Atari-57.

*Apply (inference):* Branch run-level rollouts from saved Rust states before elites or bosses, so PPO sees rare high-return paths, with mean backup because of chance. PPO and ONNX serving stay unchanged.

**Recommender regret for improving regularised RL estimation with bandits and MCTS** · Danilo Vucetic, Alexandre Larouche et al. · [arXiv 2610.32910](https://arxiv.org/abs/2610.32910) · v1 23 Oct 2026 · **Medium**

*Paper:* The paper treats generating search targets for regularised RL as a recommendation problem, and proves that uniform root sampling attains the tightest regret bounds of the algorithms analysed. In tree settings uniform sampling often beats UCT, but in the OCTAX arcade games the greedier E3W often wins at low simulation counts ([HTML](https://arxiv.org/html/2610.32910v1)).

*Apply (inference):* When MCTS generates training targets rather than choosing moves, spread root simulations across the 5–30 legal actions; Gumbel's sequential halving partly does this. At very low budgets, test a greedier allocation.

**Engineering Efficient Self-Play Chess: Search, Replay, and Throughput Under Limited Compute** · Bertil Braun · [arXiv 2609.37447](https://arxiv.org/abs/2609.37447) · v1 27 Sep 2026 · **Medium**

*Paper:* An AlphaZero loop trained from scratch on one 8-GPU node for 2.5 days. A 6.32M-parameter model reached **3,251 benchmark Elo** [3,206–3,297], and the paper documents the alternatives that failed.
- **Split-budget recipe:** searching a quarter of moves deeply spent 42.9% of search work on cheap moves that were excluded as primary training rows, with no compensating benefit.
- **Replay:** replay is prioritised by how much search changed the network's move probabilities ([HTML](https://arxiv.org/html/2609.37447v1)).
- **Code and models** are public.

*Apply (inference):* A practical checklist for a combat search-and-distil loop: prioritise replay by disagreement between search and prior, be sceptical of split-budget schemes, and use quantised inference.

**The Surprising Effectiveness of Approximate Value Iteration in Self-Play** · Raphaël Boige, Amine Boumaza, Bruno Scherrer · [arXiv 2609.09094](https://arxiv.org/abs/2609.09094) · v1 8 Sep 2026 · **Medium**

*Paper:* ε-greedy self-play with one-step negamax backups learns more accurate value functions than AlphaZero on solved games (Connect Four, Hex 7×7). Its one-step greedy policies are competitive with MCTS at much lower cost. Preliminary Othello and 9×9 Go runs train stably.

*Apply (inference):* For run-level choices, a good value net plus a one-step exact lookahead through the engine is a cheap complement to the PPO logits. Score the afterstate of each reward, shop item or path option.

**Long-Horizon Multi-Object Rearrangement via Distilled Tree Search over Continuous Actions (DISCO)** · Kallol Saha, Yining Hong et al. · [arXiv 2610.25785](https://arxiv.org/abs/2610.25785) · v1 19 Oct 2026 · CoRL 2026 Oral · **Medium**

*Paper:* DISCO iteratively distils progressive-widening MCTS into a policy-value model, bootstrapping from short-horizon single-object data and using search only during training. Without test-time search it beats BC, RL and search baselines in simulation and on a real robot.

*Apply (inference):* This is the offline expert-iteration loop for combats. Generate visit distributions and backed-up values in Rust, distil them into the ONNX nets and repeat, while keeping search at inference given the LoCM and Pokémon results.

**Lower-relevance Gumbel/AlphaZero and distillation papers**

| Paper | arXiv · v1 | Result | Use | Rating |
|---|---|---|---|---|
| Iterative Gumbel Planning for Continuous Control — Shaohuai Liu, Weirui Ye et al. | [2611.02236](https://arxiv.org/abs/2611.02236) · 1 Nov · NeurIPS 2026 | Gumbel top-k plus sequential halving over a factorised categorical proposal, with MPPI-style rounds (DMControl, HumanoidBench). | Nothing new for discrete actions; reconfirms Gumbel top-k plus halving at 8–16 simulations. | Low |
| Training a 4B Lean Prover with Search and RL: Expert Iteration vs GRPO — Bertil Braun | [2612.08936](https://arxiv.org/abs/2612.08936) · 5 Dec | 36% → 62% of 2,000 held-out problems. Expert iteration and GRPO roughly tied at matched tokens. The value model gave ~30% of the first run's gain, and a cheap proxy evaluation ranked recipes wrongly. Single runs. | Weak evidence that imitating search and policy gradient converge at matched compute; value quality is the lever. | Low-Medium |
| When Search Teaches Style — anonymous | [OpenReview PQjuM8d2S8](https://openreview.net/forum?id=PQjuM8d2S8) · public 3 Oct · *[OpenReview-only]* | With the tactical prior removed at test time, forced-defence responses rose from 13.8% to 26.3% (Gomoku) and 0.6% to 33.8% (Go). Re-enabling the prior restores about 100%. Gains: +17.3 points in distribution, +1.3 on novel positions. | Heuristics injected into training search are only partly absorbed; keep them at inference. | Low-Medium |
| LASER: Learning Where to Search — anonymous | [OpenReview dT8MlS2ZkQ](https://openreview.net/forum?id=dT8MlS2ZkQ) · public 3 Oct · *[OpenReview-only]* | A GNN picks which node to expand. Beats MCTS on Sokoban and sliding puzzles, and improves EfficientZero on Atari 100k. | — | Low |
| SuperZero — Zamiul Rashid | [2612.11802](https://arxiv.org/abs/2612.11802) · 27 Nov | Single-GPU AlphaZero for Ultimate Tic-Tac-Toe. Re-running one evaluation changed 2 of 10 championship results. | Evaluation-noise warning for small runs. | Low |
| Self-Play Search Distillation for LLM Reasoning — Molfetta, Kwan et al. | [2609.30936](https://arxiv.org/abs/2609.30936) · 25 Sep | MuZero-like self-play search records turned into chain-of-thought data. On Qwen3-4B-Base: math mean 24.1 → 36.6; held-out-game win rate 15% → 45%. | LLM-only. | Low |
| Value-guided Informative Search (APIVIS) — Shaohuai Liu, Yuning Wu et al. | [2610.01080](https://arxiv.org/abs/2610.01080) · 1 Oct | Training-time RLVR with finite-budget Gumbel search. Finite-budget halving only approximates the ideal improved policy. | Check that MCTS targets beat the raw policy before distilling. | Low |

## PPO: the critic, not the clip, is where terminal-reward training breaks

Most in-window critic papers come from LLM post-training, but their failure mode is yours: one terminal outcome after a long trajectory. They agree that the critic, not the policy objective, is the bottleneck. Your deployment makes the fix cheap: ONNX ships only the actor, so the critic can be wide, deep and privileged at zero inference cost.

Two results conflict, and only your own A/B can settle them. HL-Gauss helped under adaptive curricula (2611.08787, below), while EasyPPO beat HL-Gauss PPO in LLM training. On the actor side, LOCAL is the one change with strong discrete-action evidence.

**Shared Actors Need Not Share Critics: Effects of Value Mismatch in Parallel Reinforcement Learning** · Zhenya Liu, Yang Meng et al. · [arXiv 2608.26481](https://arxiv.org/abs/2608.26481) · v1 27 Aug 2026 · **High**

*Paper:* One critic shared across environments with different expected returns must average conflicting value targets. This shifts advantages within each environment, "reinforcing unhelpful actions while attenuating or even reversing useful ones". The fix gives only the critic a logged environment index, through a multi-head or FiLM-conditioned critic. On Procgen (16 games, 200 pinned levels, 25M steps), conditioned critics had a higher final mean in all 16 games. The multi-head critic raised aggregate normalised return on 600 unseen levels per game by **40.8%** ([HTML](https://arxiv.org/html/2608.26481v1)).

*Apply (inference):* Each seed, character and ascension is a different "level". Condition the critic on character, ascension and act first. Then try hidden state the actor never sees: draw-pile order, upcoming reward, event and relic pools, and boss identity. This is the top item to try.

**Rethinking Critic Learning in PPO: Understanding and Mitigating Value Flattening (SP³O)** · Yizhuo Li, Jianhao Yan et al. (12 authors) · [arXiv 2609.18708](https://arxiv.org/abs/2609.18708) · v1 16 Sep 2026 · **High**

*Paper:* Under terminal-only reward, the PPO critic separates trajectories but stays nearly flat within each one, while MC estimates swing at key steps. The authors trace this to an implicit variance penalty in per-step MSE and to redundant updates from correlated states; a FrozenLake study shows the effect grows with state-space size. SP³O applies the value loss to only **3 well-separated states per response**.
- **Math results** (in-domain, avg@32): Qwen3-4B-Base **37.60 → 45.57** (GRPO 39.26); Qwen3-8B-Base **48.50 → 50.51** (GRPO 47.91) ([HTML Table 1](https://arxiv.org/html/2609.18708v1)).
- **Ablation:** supervising more anchors drifts back toward dense PPO.

*Apply (inference):* A run of hundreds to thousands of decisions with one win/loss bit is the textbook case. Compare the critic's within-run value curve against engine MC rollouts at post-elite, post-boss and post-shop checkpoints. If it is flat, subsample value targets: a few states per run, or stratified per act.

**Proximal Actor-Critic (PAC)** · Zikang Shan, Han Zhong et al. · [arXiv 2612.10857](https://arxiv.org/abs/2612.10857) · v1 7 Dec 2026 · **High**

*Paper:* PAC replaces MSE with a **binary cross-entropy critic** and adds proximal regularisation to online critic updates, which reduces in closed form to value-space smoothing. The BCE choice is motivated by alignment with LLM cross-entropy pretraining. On multi-turn search tasks it reports, against GRPO:
- up to **3.7×** sample efficiency and **2.4×** wall-clock speed;
- +3.3 points in distribution and +7.4 out of distribution;
- 3.1× fewer tokens and 26% fewer tool calls.

It scales from 0.6B to 32B ([abs](https://arxiv.org/abs/2612.10857)).

*Apply (inference):* A BCE P(win) head for a small game network is my inference, not a paper result, but it fits a binary run outcome. A calibrated P(win) is also a better MCTS leaf value. A trust-region term on critic updates is a few lines to add.

**EasyPPO: Stabilizing the Critic Is Key** · Xuanyi Zhou et al. (10 authors, incl. Joseph E. Gonzalez) · [arXiv 2609.36802](https://arxiv.org/abs/2609.36802) · v1 29 Sep 2026 · **Medium**

*Paper:* EasyPPO makes three changes:
- overlong filtering applies to the actor only, so the critic still learns from truncated rollouts;
- critic regression is reweighted by the inverse standard deviation of each prompt's sampled returns;
- critic minibatches are smaller.

It beats vanilla PPO, VAPO and HL-Gauss PPO, with relative gains of 14.89% (FrontierCS coding), 2.28% (AIME24) and 9.47% (Search-R1).

*Apply (inference):* If you truncate runs into fixed-length segments, keep truncated segments for the critic with bootstrapped returns. Try per-seed or per-ascension return-variance normalisation and separate, smaller critic minibatches.

**LOCAL: Local-Curvature Advantage Logit Regression for Scalable Policy Optimization** · Yingxiao Huo, Yihe Zhou et al. · [arXiv 2612.04462](https://arxiv.org/abs/2612.04462) · v1 2 Dec 2026 · **High**

*Paper:* The tabular natural-policy-gradient update fixes target logits only up to a state-dependent offset. LOCAL removes that offset by centring the logit update under the old policy and regresses relative logit changes, which preserves local Fisher curvature. It is first-order, has a Top-K variant for huge action spaces, and uses PPO's GAE advantages unchanged. Results over 5 seeds, against PPO, ACKTR, V-MPO and MDPO:
- **Procgen:** IQM **26.00 → 42.48** against the strongest baseline (PPO).
- **Atari:** it beat the strongest baseline per metric by **44.0% / 90.6% / 52.1%** (IQM / mean / median human-normalised) ([HTML](https://arxiv.org/html/2612.04462v1)).

*Apply (inference):* Swap the clipped-ratio actor loss for LOCAL, centring over legal actions under the old policy so masks carry over. The rollout and GAE pipeline do not change. Of all the actor-side changes in the window, this has the best discrete-action evidence.

**On Action-Component Subset Ratios in PPO for Factored Action Spaces** · Mathis Le Bail, Clément Elliker et al. · [arXiv 2612.17781](https://arxiv.org/abs/2612.17781) · v1 10 Dec 2026 · AAAI-27 · **Medium** (High if you factor actions further)

*Paper:* The paper proves that component-subset ratio objectives are exact importance-sampling surrogates for mixtures of "hybrid" policies, and adds Mixture-Transfer Weighting (MTW). On Lifelong Multi-Agent Path Finding with up to 50 components, joint ratios were best with few components and single-component ratios on large instances; MTW added gains.

*Apply (inference):* For card × target (2–3 components), keep the joint ratio. If you decompose shop baskets or multi-card selections into many components, switch to per-component ratios with MTW.

**Ordered Policy Optimization (OPO)** · Dongkyu Derek Cho, Pan Xu · [arXiv 2611.08936](https://arxiv.org/abs/2611.08936) · v1 6 Nov 2026 · NeurIPS 2026 · **Medium**

*Paper:* OPO sorts each minibatch's importance ratios and gives the extreme tail adaptive per-sample clip radii from a fixed generalised-Pareto profile. It is still first-order. On MuJoCo it competes against PPO, PPO-KL, TR-PPO, SPO and PPO-λ. On Atari (3 seeds) it "often matches or exceeds" SPO's gains over PPO, but no aggregate number was reported ([HTML](https://arxiv.org/html/2611.08936v1)).

*Apply (inference):* This is a second candidate after LOCAL if clipping misbehaves. The discrete-action evidence is weaker.

**Adaptive Expert Guidance for Efficient On-Policy Reinforcement Learning** · Daniele Affinita, Ming Xu et al. · [arXiv 2610.06019](https://arxiv.org/abs/2610.06019) · v1 5 Oct 2026 · **High**

*Paper:* Episodes are split into k-step blocks. At each block boundary a Bernoulli(λ) switch hands the whole block to the expert or to the learner, and the learner trains only on its own blocks, using a block-level advantage. λ is learned by policy gradient: its gradient equals the expert's advantage, and a price term drives it to zero once the learner matches the expert. Across 34 DMControl and MiniGrid tasks, with discrete and continuous actions and experts of varying quality, it beat guided and unguided baselines with little hyperparameter tuning ([HTML](https://arxiv.org/html/2610.06019v1)).

*Apply (inference):* Natural blocks are combats, floors or acts. The expert can be combat MCTS, or a heuristic or ranker bot for map, shop and rewards. This attacks the cold-start problem where a fresh run policy almost never sees a win.

**An Empirical Study of Reinforcement Learning Scaling Laws** · Zeyu Zheng, Clare Lyle, Khimya Khetarpal, Will Dabney · [arXiv 2610.33420](https://arxiv.org/abs/2610.33420) · v1 24 Oct 2026 · **High**

*Paper:* Using A2C on Starpilot and Craftax, optimal model size, batch size and learning rate follow power laws in FLOPs, and the predictions held up to two orders of magnitude more compute.
- **Metric:** a single-agent **Elo** over checkpoint pairs on a fixed evaluation set scaled log-linearly; mean return did not.
- **Craftax:** at 1e19 FLOPs it reached **54.0%**, against a previous best of 20.6%.
- **Model size:** the compute-optimal size was non-monotonic, which the authors attribute to ray interference between reward sources.
- **Entropy:** the optimal entropy coefficient was stable across budgets ([HTML](https://arxiv.org/html/2610.33420v1)).

*Apply (inference):* Rate checkpoints by Bradley-Terry/Elo on fixed seed panels rather than raw win rate. Grid-search learning rate × batch size cheaply on short runs and extrapolate. Ray interference is a warning against piling shaping terms (floor, elite, HP) onto the win/loss reward.

**The Fidelity-Resolution Principle: When Fine-Grained Credit Helps or Hurts RL** · Giuseppe Ettorre, Cosimo Galeone et al. · [arXiv 2612.24328](https://arxiv.org/abs/2612.24328) · v1 15 Dec 2026 · **Medium**

*Paper:* Whether fine-grained credit helps depends on the critic's **transition-value** fidelity, not its state-value accuracy. At a fidelity of 0.05, localised credit was worse than critic-free outcome-level training in all eight controlled MDPs, and the break-even fidelity was about 0.39–0.77. The optimal GAE λ shifted toward coarse credit as fidelity fell. In an LLM setting, a critic with state-value correlation 0.52 had a transition-value correlation of only 0.106.

*Apply (inference):* Measure the correlation of V(s′) − V(s) with MC-estimated deltas from engine rollouts, and use it to set λ. With low fidelity, stay near λ ≈ 0.95–1.0 for the run-level policy.

**To Critic Or Not To Critic** · Jason Wei, George Pu et al. · [arXiv 2611.32013](https://arxiv.org/abs/2611.32013) · v1 24 Nov 2026 · **Medium**

*Paper:* The study spans more than 1,200 runs (96 with LLMs). PPO leads at small batch sizes. GRPO overtakes heavily bootstrapped PPO and ties lightly bootstrapped PPO at large batches, and longer horizons delay that crossover. The control tasks are only Pendulum and HalfCheetah.

*Apply (inference):* With a fast simulator and large batches, try lighter bootstrapping. As an ablation against the learned critic, use a group-relative baseline: K rollouts from the same seed or state.

**Best Practice Critic Optimization (BPCO)** · Penghui Qi, Xiangxin Zhou, Wee Sun Lee · [arXiv 2608.23566](https://arxiv.org/abs/2608.23566) · v1 24 Aug 2026 · **Medium**

*Paper:* A stable critic recipe for LLM RL:
- value predictions bounded to the reward range;
- MC value targets;
- unnormalised advantages and length-adaptive GAE;
- critic inputs that the policy does not see.

It matched or exceeded a group-based baseline while sampling one response per prompt, from 1.5B to 30B-A3B models.

*Apply (inference):* Bound V to [0,1] with a sigmoid or classification head, use MC targets for the run-level critic, and pair this with the privileged inputs from item 1.

**Reusing Past Samples in PPO** · Alessandro Montenegro, Riccardo Venturelli et al. · [arXiv 2610.01399](https://arxiv.org/abs/2610.01399) · v1 1 Oct 2026 · **Medium** — and **Policy as Data: Replay-Based Policy Dual Averaging via Advantage Regression (RDA2C)** · Nianli Peng, Geoffrey J. Gordon, Kianté Brantley · [arXiv 2610.04638](https://arxiv.org/abs/2610.04638) · v1 3 Oct 2026 · **Medium**

*Paper:*
- **Reusing Past Samples:** reusing a window of the last few iterations under multiple importance weighting, with policy-improvement lower bounds, gives better final performance on MuJoCo; excessive reuse hurts.
- **RDA2C:** it stores critic-labelled advantages and derives the policy by regularised dual averaging. It beat PPO on 6 of 8 MuJoCo tasks and 8 of 12 Atari games.

*Apply (inference):* When engine rollouts are the bottleneck, a 2–4-iteration replay window inside your PPO loss is the cheap first step. Neither paper tests long-horizon sparse-reward tasks.

**Learning to Act with World Models by Valuing What Comes Next (WM-PPO)** · Chenghao Gao, Zhi Zhang et al. · [arXiv 2611.12200](https://arxiv.org/abs/2611.12200) · v1 9 Nov 2026 · **Medium**

*Paper:* For every action the policy samples, executed or not, a world model predicts the next observation and the critic scores it, weighted by a reliability gate. Success rose from 63.5% to 87.5% on ALFWorld and from 39.3% to 52.9% on ScienceWorld (LLM agents).

*Apply (inference):* You do not need the model. The engine gives exact afterstates for every card reward, shop item and map branch, so add an auxiliary loss on critic-scored afterstates of all legal options at each non-combat decision.

**Lower-relevance PPO and critic papers**

| Paper | arXiv · v1 | Result | Use | Rating |
|---|---|---|---|---|
| TPPO: Tracking-Value PPO — Futing Wang, Chenxi Li et al. | [2610.16794](https://arxiv.org/abs/2610.16794) · 12 Oct | Critic as a running sum of per-position outputs through a sigmoid: +7.0 / +8.4 over PPO (Qwen3-4B/8B-Base). Same group as SP³O. | Only if the run policy is a sequence model over decision history. | Low-Medium |
| Short-to-Long: Detached Features (S2L) — Tong Che, Boris Ivanovic, Marco Pavone | [2610.30461](https://arxiv.org/abs/2610.30461) · 21 Oct | Short-γ value nets feed stop-gradient features into the long-horizon learner. Better on 40 of 57 Atari games (PQN, SAC/DDPG; not PPO). | Per-combat or per-floor value heads as auxiliary features for the run critic. | Low-Medium |
| VaDar — Shashwat Saxena, Mehul Goel et al. | [2610.26629](https://arxiv.org/abs/2610.26629) · 19 Oct | One unconditioned policy maximises a combination of per-subgoal critics. First to solve hard long-horizon RoboCasa tasks from near-zero BC. | Per-milestone critics (survive act 1, beat boss) feeding the advantage. | Low-Medium |
| FOCUS: Active Critic Learning — Zhengping Jiang, William Jurayj et al. | [2610.35801](https://arxiv.org/abs/2610.35801) · 26 Oct · *[abstract-level]* | Samples continuations where they most reduce critic error. 55.4 vs 48.2 on BrowseComp-Plus against GRPO/VinePPO. | Branch MC rollouts from the states where the critic is least certain. | Low-Medium |
| PACT — Jiayan Fu, Hang Xu et al. | [2609.26355](https://arxiv.org/abs/2609.26355) · 22 Sep | Actor-then-critic update order with importance-sampling-corrected critic training: 72.87% on agentic math, +13.16 over PPO. | — | Low |
| Simple Actors and Deep Critics (LAC) — Guhyeon Kang, Jaehwi Lee, Minhae Kwon | [2608.26659](https://arxiv.org/abs/2608.26659) · 27 Aug · CIKM 2026 | Deep critics fixed with residual MLPs, n-step targets and a categorical value loss (offline RL). | Supports putting capacity in the non-exported critic. | Low |
| Semi-Privileged Critics for Real-World RL | [2612.23433](https://arxiv.org/abs/2612.23433) · 14 Dec 2026 | VLM-supplied critic-only state attributes (robotics). | More support for privileged critics. | Low |
| Instability of Meta-Learning Intrinsic Rewards — Dilith Jayakody, Domenic Rosati, Janarthanan Rajendran | [2612.00694](https://arxiv.org/abs/2612.00694) · 1 Dec · NeurIPS 2026 | With a shared encoder, dense intrinsic rewards blow up value losses and collapse the policy; Phasic Policy Gradient (PPG) decoupling fixes it. | If you add shaping or intrinsic rewards, separate the actor and critic trunks. | Low-Medium |
| RFF-RND — Minseok Jeong, Yechan Lee et al. | [2611.33850](https://arxiv.org/abs/2611.33850) · 25 Nov · NeurIPS 2026 | Random Fourier Feature target fixes RND over-generalisation (PPO; Montezuma and others). | — | Low-Medium |
| Score Centering — Martin Marek, Max Ryabinin; Drift and Distance — Shu Liu, Qi Fang, Shubham Agarwal | [2609.20807](https://arxiv.org/abs/2609.20807) · 17 Sep; [2612.21267](https://arxiv.org/abs/2612.21267) · 14 Dec | An additive centering term cancels drift between training and inference engines. It can still collapse with small, stale batches. | Log per-state log-prob gaps between the ONNX actor and the PyTorch learner. | Low-Medium |
| bf16 Rounding Silently Discards Most RL Policy Updates — Andrew Gao, William Gao | [2610.41073](https://arxiv.org/abs/2610.41073) · 29 Oct | Only 0.4–0.5% of served weights change per step. Stochastic-rounding export ("Fair Cast") was ahead in 18, tied in 6 and behind in 1 of 25 seed pairs, +6.1 points on average. | Check whether a quantised ONNX export lags the learner. | Low-Medium |
| Long-Horizon RL Needs Muon — Kai Ruan, Jinghao Lin et al. | [2610.20256](https://arxiv.org/abs/2610.20256) · 14 Oct | Muon plus truncated importance sampling for long-horizon LLM agents (work in progress). | Optimizer swap only. | Low |
| Spatial But Not Temporal Reward Sparsity — John J. Vastola, Kanaka Rajan | [2611.37882](https://arxiv.org/abs/2611.37882) · 27 Nov | Theory: spatial sparsity slows learning exponentially; delay is comparatively benign. | Supports experts or curricula over discount tweaks. | Low |
| PPO-FP16 ([2610.13306](https://arxiv.org/abs/2610.13306), 9 Oct); PPO-DAZ3 ([2610.32194](https://arxiv.org/abs/2610.32194), 23 Oct); Free Everywhere, Exact on Trees ([2609.39634](https://arxiv.org/abs/2609.39634), 30 Sep); MINT ([2611.24413](https://arxiv.org/abs/2611.24413), 18 Nov); Eligibility-trace step sizes ([2611.29178](https://arxiv.org/abs/2611.29178), 22 Nov) | arXiv | Throughput, toy-benchmark clipping and off-policy trace work. | — | Low |
| Plasticity: SingularClip ([2608.18319](https://arxiv.org/abs/2608.18319)), Load Balancing Neurons ([2611.32691](https://arxiv.org/abs/2611.32691)), Do Dead Units Stay Dead? ([2612.17786](https://arxiv.org/abs/2612.17786)), Bridging Exploration and Loss of Plasticity ([2610.36309](https://arxiv.org/abs/2610.36309)), SPM ([2612.08289](https://arxiv.org/abs/2612.08289)) | arXiv, 18 Aug – 10 Dec | Continual or value-based; no PPO-on-games win. | LayerNorm and resets stay the default. | Low |
| Continuous-control entropy: Where Entropy Is Measured Matters ([2608.24488](https://arxiv.org/abs/2608.24488)); FERPO ([2610.02198](https://arxiv.org/abs/2610.02198)) | arXiv | Continuous actions only. | — | Low |

## Long horizons: restart from saved states, start easy, watch the learner

Long-horizon results in the window favour mechanics your engine already supports over elaborate curriculum design: restarting from saved mid-run states, and simple success-driven difficulty. They also place the failure in the learner (parameter growth, decaying value ordering) rather than in the level generator. Four papers converge on restarts and continuation feedback: NetHack+, the Craftax program policies, Anchor-and-Harvest and CounterPlay.

**Training Stability under Adaptive Curricula** · Johan Obando-Ceron, Walter Mayor, Michael Dennis, Aaron Courville, Pablo Samuel Castro · [arXiv 2611.08787](https://arxiv.org/abs/2611.08787) · v1 5 Nov 2026 · **High**

*Paper:* Under unsupervised environment design (UED) curricula, PPO students develop parameter-norm growth, degraded ordering between value estimates and outcomes, and lost representational diversity, all tied to stagnation. Stabilising the learner improves long-horizon performance and zero-shot generalisation "without changing the curriculum rule or increasing environment interaction". Of the interventions screened (weight clipping, weight decay, spectral norm, ReGen, HL-Gauss), **weight clipping + HL-Gauss** gave the most consistent gains under PLR, with the largest gain in the most complex Kinetix configuration ([HTML](https://arxiv.org/html/2611.08787v1)).

*Apply (inference):* Add three dashboard signals: parameter norms, the rank correlation between predicted value and realised win/loss on fresh seeds, and trunk feature rank. Treat weight clipping plus HL-Gauss as the first fix for late-training stagnation, and A/B it against EasyPPO-style regression.

**NetHack+: A Configurable Environment for Long-Horizon Agent Research** · Jonathan Liu, Alex L. Zhang, Seth Karten · [arXiv 2612.06161](https://arxiv.org/abs/2612.06161) · v1 3 Dec 2026 · **Medium**

*Paper:* A refactor of NLE with 17 difficulty settings and **2.1×** NLE throughput (64 games per thread). Checkpoint/restore is over 20× faster than NLE. It is integrated into PufferLib and Prime Intellect verifiers.
- **Results:** its checkpoint-exploration agent (PAE) reaches 11.4% BAL_min and 34.7% BAL_max, which is 8.6× and 3.5× a single life.
- **Equal attempts:** against best-of-k independent lives with the same number of attempts, the advantage is only **1.6–2.8×**.
- **With fog of war:** 6.0% / 30.9%, against 4.0% / 13.2% for the strongest BALROG single-life entry ([abs](https://arxiv.org/abs/2612.06161)).

*Apply (inference):* This independently validates your design (fast re-implementation with save/restore and difficulty knobs). It also shows that much of the "checkpoint search" headline is just more attempts, so compare any restart method against best-of-k at equal compute.

**Continuation-Guided LLM Evolution of Program Policies and Goal Compilers in Craftax** · Víctor Gallego · [arXiv 2611.19537](https://arxiv.org/abs/2611.19537) · v1 14 Nov 2026 · **Medium**

*Paper:* Coding agents evolve program policies for full Craftax.
- With episode-level feedback alone, fewer than 1% of runs reach the final level.
- With a cascade of feedback from continuations restarted at intermediate states, 50% reach it and 28% kill the final boss.
- Goal compilers searched only on short tasks transfer zero-shot to long ones, with no inference-time LLM calls.

*Apply (inference):* End-of-run feedback alone stalls on long horizons. Evaluate and train from intermediate saved states, with per-act sub-evaluations.

**Anchor-and-Harvest Curriculum: A Fully Unmasked Non-LLM Curriculum for Craftax** · Jiayu Zhu, Luyuan Li et al. · [arXiv 2610.15328](https://arxiv.org/abs/2610.15328) · v1 11 Oct 2026 · **Medium** · *[abstract-level]*

*Paper:* A rule-based curriculum combining achievement tasks, harvested start states from earlier progress, difficulty adaptation and original-task practice, with all 43 actions unmasked.
- At about 2.0B PPO transitions it reaches **46.70 ± 0.57** native return, against 41.91 ± 1.01 for PPO-GTrXL with the same architecture.
- That is comparable to reported LLM-generated curricula (80B DiCode mean 45.88; 235B mean 48.55).
- The deepest-floor achievements remain unsolved.

*Apply (inference):* This is non-LLM evidence for starting PPO episodes from harvested act-2 and act-3 states of good runs, plus simple difficulty adaptation.

**CounterPlay: Counterfactual Post-Training for Self-Play Driving Policies** · Jiarong Wei, Yin Wu, Runkai He, Abhinav Valada · [arXiv 2609.21617](https://arxiv.org/abs/2609.21617) · v1 18 Sep 2026 · **Medium**

*Paper:* Post-training runs in PufferDrive on 80,000 WOMD scenarios. After a failure, the policy's value estimates pick an earlier stored state to backtrack to, and the policy retries under alternative reward-conditioned styles. Verified successes are distilled. It reaches state of the art on BehaviorBench with 1B post-training transitions, **1%** of the anchor's 100B self-play budget.

*Apply (inference):* Restore just before a lost combat or a suspect card pick, retry the alternatives in the engine, and distil the successful retries into the run policy.

**Is It the Curriculum or Just the Easy Start? Benchmarking UED on Quadrupeds** · Jakub Gilewicz, Dominik Galus, Piotr Wojdas · [arXiv 2610.40364](https://arxiv.org/abs/2610.40364) · v1 29 Oct 2026 · **Medium**

*Paper:* The benchmark compares 14 curricula driving one PPO student at matched budgets. Easy-level methods fill the top groups, and a success-driven curriculum is top most often. Uniform domain randomisation is never in a top group, and PAIRED is not outside one robot.

*Apply (inference):* Raise ascension when win rate crosses a threshold, and oversample easier seeds early, before investing in regret-based level selection. The domain is robotics.

**What Does a ProcGen Generalization Gap Measure? Action Rules, Residual Entropy, and the Missing Random Floor** · Abhisek Keshari · [arXiv 2609.32532](https://arxiv.org/abs/2609.32532) · v1 26 Sep 2026 · **Medium**

*Paper:* Across 8 ProcGen environments, the test-time action rule (argmax vs sampling) changes what is measured. In miner, the sampled policy scores 5.1× the random floor while argmax falls below it. 9 of 12 audited codebases sample without an explicit choice.

*Apply (inference):* Report held-out-seed win rates for both argmax and sampled ONNX play, against a random or heuristic floor, especially when comparing against MCTS-augmented play.

**Beyond Temporal Proximity: Explanatory World Models for Credit Assignment in RL (EWM)** · Oriol Corcoll, Qiyao Wei, Ciarán Mark Gilligan-Lee · [arXiv 2610.13504](https://arxiv.org/abs/2610.13504) · v1 9 Oct 2026 · **Medium** (Medium-High if you accept LLM calls in training)

*Paper:* The explainer is a **frontier LLM** (Claude Sonnet 4.5 in the experiments). One call per trajectory returns an explanation graph, through which reward is redistributed recursively.
- **Crafter:** EWM beats PPO in all eight tested combinations of discount factor and episode cap, in a setting where vanilla PPO "clearly cannot learn".
- **WordCraft:** only EWM solves the 3-mix split, and it beats the LLM reward-redistribution baseline LaRe.
- **Framing:** the paper is framed around generative recommenders and also tested on KuaiRand ([HTML](https://arxiv.org/html/2610.13504v1)).

*Apply (inference):* Wins often trace to a few early decisions, such as a key relic or an act-1 scaling card. The cost is an LLM call per run. The exact substitute is counterfactual same-seed reruns in the engine: swap the pick, replay, and attribute the difference.

**The Predictive–Optimization Gap in GuanDan Self-Play** · Qicheng Zou, Biao Yuan et al. · [arXiv 2610.29411](https://arxiv.org/abs/2610.29411) · v1 21 Oct 2026 · **Medium** · *[abstract-level]*

*Paper:* Changes in a frozen match-win predictor (ΔΦ) were used as round-level supervision in DanZero-style self-play. One selected lineage beat its baseline. However, **none of five pre-registered replication seeds was positive**, the pooled ten-seed interval included zero, and effects flipped sign across iterations.

*Apply (inference):* A value net that predicts run outcomes well is not automatically good PPO shaping (for example ΔV between floors). Test any shaping change with multiple, pre-registered seeds.

**Lower-relevance long-horizon papers**

| Paper | arXiv · v1 | Result | Use | Rating |
|---|---|---|---|---|
| Anticipating the Consequences of Curriculum Decisions with LLMs — Octavio Pappalardo, Nathan Herr, Tim Rocktäschel | [2610.04604](https://arxiv.org/abs/2610.04604) · 3 Oct | LLM estimates of downstream benefit plus learning progress over 256 textual Craftax goals. | Weak: few discrete "tasks" in a deckbuilder. | Low-Medium |
| GlyphBench — Roger Creus Castanyer, Marc-Alexandre Côté et al. | [2609.34214](https://arxiv.org/abs/2609.34214) · 28 Sep | 360+ tasks. Glyph observations beat text and pixels in Craftax. RL on 100 tasks lifts Qwen3.5-4B to 63.48% on held-out Reasoning Gym. | — | Low-Medium |
| Goal-Guided RL via Fine-Tuning VLMs — Yajie Qi, Wei Wei et al. | [2611.25742](https://arxiv.org/abs/2611.25742) · 19 Nov | Goal-preference dataset (CCGP-2M) plus VLM fine-tuning and online goal-guided RL in Craftax-Classic; diamonds earlier. | — | Low |
| Abstractions for Scaling RL in JAX (boonta) — Noah Farr | [2611.41000](https://arxiv.org/abs/2611.41000) · 30 Nov | PPO 3.7× faster on Craftax-Classic at fixed global batch, same returns. | Only if the learner moves to JAX. | Low-Medium |
| Jaxnasium — Koen Ponse, Aske Plaat, Thomas M. Moerland | [2610.36075](https://arxiv.org/abs/2610.36075) · 26 Oct | PyTree spaces across 11 suites and 300+ environments. | Pattern for nested observations and factored actions. | Low |
| Visualizing the World Model in an Agent's Value Function ([2610.14186](https://arxiv.org/abs/2610.14186)); RIDGE ([2611.05601](https://arxiv.org/abs/2611.05601)); Scaling Empowered Agents ([2610.13002](https://arxiv.org/abs/2610.13002)); ZeroHero ([2611.34635](https://arxiv.org/abs/2611.34635)) | arXiv | Crafter probes, reward blending and small language agents. | — | Low |

## PufferLib 5.0 went C/CUDA-only: a Rust engine needs a C shim or another trainer

### The release and what changed

**PufferLib 5.0** · Joseph Suarez / PufferAI · GitHub release `5.0-experiments`, **13 Sep 2026** · no paper, no blog post ([releases](https://github.com/PufferAI/PufferLib/releases)).

According to the docs, the native backend is "~10,000 lines of CUDA C" (about 5,000 for training). It implements a PPO variant with synchronous or one-epoch-stale Cleanba-style asynchronous training, a MinGRU + highway "PufferNet", and Protein sweeps. It has "a solid --cpu eval mode but no CPU training option". The Python/third-party environment path is gone because "It was all 100x+ slower than PufferLib is now" ([docs](https://puffer.ai/docs.html)).

The repository shows these algorithm changes ([branch 5.0](https://github.com/PufferAI/PufferLib/tree/5.0); [default.ini](https://github.com/PufferAI/PufferLib/blob/5.0/config/default.ini)):
- **Removed:** prioritized replay and advantage normalisation (commit of 14 Aug 2026: "no prio, no adv norm").
- **V-trace:** clipping is optional and off by default.
- **Asynchronous training:** one-epoch-stale async is on by default.
- **Optimizer:** Muon is the only optimizer, with bf16 Newton–Schulz by default.
- **Replay ratio:** `replay_ratio` (default 1.0, swept 0.25–4.0) replaces epochs.
- **Self-play:** a self-play pool against historical checkpoints, with a bot-ladder Protein objective.
- **Defaults:** lr 0.015 with cosine anneal, γ 0.995, λ 0.90, clip 0.2, vf_coef 2.0, horizon 64, minibatch 8192, 4096 agents, a 128-wide 4-layer net.
- **Speed:** a 9 Dec commit claims about 15% more speed and 20% less VRAM.
- **Ocean environments:** added a Craftax C port at parity with JAX, NetHack, OSRS and the card game tripletriad.

No ablation exists for any of these changes. The repository holds unpublished study scripts (off-policy scaling, seed sensitivity, score noise).

### What it means for your Rust engine (inference)

5.0 trains only environments written against its C header: `puf_init`, `puf_reset`, `puf_step`, `puf_log` and `puf_close`, over contiguous observation, action, reward, terminal and `action_mask` buffers. These are compiled into the CUDA trainer and need an NVIDIA GPU ([pufferenv.h](https://github.com/PufferAI/PufferLib/blob/5.0/src/pufferenv.h)). There is no PyO3 path into 5.0 training. You have three options:
1. Build the engine as an `extern "C"` static library behind a thin C shim that fills those buffers. Your PyTorch policy, value and ranker code would not come with it, and combat MCTS would run inside `puf_step` on the CPU.
2. Stay on PufferLib 3.x or 4.0, which still have the Python API.
3. Keep your trainer and port the ideas.

The papers reporting big PufferLib speed-ups all have cheap per-step simulators and small nets. A full three-act run with MCTS in combats is CPU-bound on the engine, so 5.0's GPU-side wins (cudagraphs, fused kernels, bf16) address the smaller share of wall-clock. Its default replay ratio of about 1 is the wrong regime when samples are expensive; the VISTA authors note PufferLib's sample budgets are not comparable with multi-epoch PPO.

The portable pieces:
- **Muon,** with fp32 or fp16 orthogonalisation for small matrices (see 2612.08388 below).
- **Cosine learning-rate schedule.**
- **A replay-ratio sweep.**
- **MinGRU / highway trunks.**
- **Protein-style sweeps** that treat wall-clock cost as a second objective, checked against random search (2612.05591).
- **On the environment side,** in-process threads writing into pinned or shared buffers, which you can build in Rust with Rayon and zero-copy NumPy views.

Prioritized replay deserves an A/B in your own trainer. The pre-window 3.0 blog said it helped most with sparse rewards ([blog](https://puffer.ai/blog/ppo/)), and 5.0 dropped it without evidence. No in-window paper applies PufferLib to a card or turn-based game or integrates it with PyO3/Rust.

### In-window papers that use PufferLib

**VISTA: An Attention-Based Multi-Agent RL Architecture for Space Situational Awareness Sensor Tasking** · Leiva-Vélez, Claudio Quiros et al. · [arXiv 2609.23875](https://arxiv.org/abs/2609.23875) · v1 20 Sep 2026 · **High** (as a template; not to be confused with the LLM harness VISTA, 2610.02200)

*Paper:*
- **Setup:** a C simulator "integrated with PufferLib", with entity attention + LSTM + a pointer head over a changing candidate set. Each policy is warm-started by DAgger imitation of a model-based planner, then improved with PPO.
- **Tuning:** both the model and a flat-LSTM baseline were tuned with PufferLib Protein (250M-transition trials) on one L40.
- **Results:** VISTA has 52,770 parameters against 2,678,816 for the baseline, which needed a 500-run search. It beats all baselines, e.g. 10.5% lower catalogue uncertainty with 12 telescopes and 20,000 objects ([HTML](https://arxiv.org/html/2609.23875v1)).

*Apply (inference):* This is the closest template for your setup: a custom native simulator, a pointer head over variable candidates (rewards, shop, map nodes), and DAgger from a planner followed by PPO. That recipe maps onto distilling MCTS into the run policy, then fine-tuning.

**Robustifying Neural Policies for Planetary Landing through Population-Based Adversarial RL** · Leiva-Vélez, Scorsoglio et al. · [arXiv 2612.22440](https://arxiv.org/abs/2612.22440) · v1 14 Dec 2026 · **Medium**

*Paper:*
- **Stack:** a C simulator on PufferLib **4.0**, because "the league was simpler to implement on it". It runs at about **3.4M steps/s** on one L40, so 5×10^8 steps take about an hour.
- **Tuning:** four staged Protein sweeps (400, 100, 48 and 24 runs). Best configurations were re-confirmed on new seeds and frozen before the next stage ([HTML](https://arxiv.org/html/2612.22440v1)).

*Apply (inference):* Reuse the staged sweep-then-freeze protocol with seed re-confirmation for run-level PPO. Note that the authors chose 4.0 over 5.0 for a custom training loop.

**Tuning the Tuner: The Hyper-Hyperparameter Sensitivity of AutoRL** · Jacob Adkins, Michael Bowling, Adam White · [arXiv 2612.05591](https://arxiv.org/abs/2612.05591) · v1 3 Dec 2026 · NeurIPS 2026 · **Medium**

*Paper:* SMAC3 + Hyperband tuning PPO is itself sensitive to its own settings. Per environment, it fell short of the best of **64 random PPO configurations**. Protein was not tested.

*Apply (inference):* Keep a random-search control for any tuner, and budget for re-running winners on fresh seeds.

**Muon can fail silently on small blocks** · Jinhua Wang, Leo Brunswic, Biswa Sengupta · [arXiv 2612.08388](https://arxiv.org/abs/2612.08388) · v1 4 Dec 2026 · **Low**

*Paper:* bf16 Newton–Schulz diverged on small blocks in 6 of 8 pre-registered unguarded runs; an fp16 iteration or a wider margin fixed it. The paper cites a Lean 4 model of PufferLib's trainer.

*Apply (inference):* If you adopt Muon for small policy and value layers, use fp32 or fp16 orthogonalisation or log orthogonality error. Whether PufferLib's own coefficients are affected is unverified.

**Lower-relevance PufferLib, PufferDrive and throughput papers**

| Paper | arXiv · v1 | Result | Rating |
|---|---|---|---|
| Learning in Dreams, Winning in Reality (Ten-Hero MOBA) — Jordy Kieto | [2610.08033](https://arxiv.org/abs/2610.08033) · 6 Oct | Unmodified Ocean MOBA and PufferNet. A policy trained only in a learned world model wins 70.2% as radiant (421/600) and 0% as dire, for $382 of compute. Learned-model exploitation is "invisible from inside the dream". | Low |
| From Offline Trajectories to Online Adaptation (JEPA, Pokémon Red) — Stefano Campese, Alessandro Moschitti | [2612.24160](https://arxiv.org/abs/2612.24160) · 15 Dec | Diverse biased-random trajectories made better encoder pretraining data than logs from a PufferLib-trained expert. | Low |
| PlayTrain — Truong, Ying, Gershman, Irie | [2609.09059](https://arxiv.org/abs/2609.09059) · 8 Sep | EnvPool-style in-process threads writing straight into the trainer buffer; over 1M agent decisions/s on one node. | Low |
| rl-triton — Lars Simon Zehnder | [2608.17641](https://arxiv.org/abs/2608.17641) · 18 Aug | GAE/V-trace as an associative scan, 1.6–5.70× faster than torch-compile. PufferLib 3.0's kernel is faster at sequence length ≤ 16. | Low |
| PufferDrive users: What Emerges and What Breaks in Self-Play Driving ([2608.30819](https://arxiv.org/abs/2608.30819), 31 Aug); Comfort by Construction ([2609.13011](https://arxiv.org/abs/2609.13011), 11 Sep); Uncertainty-Driven Self-Play ([2610.19714](https://arxiv.org/abs/2610.19714), 14 Oct, >1M steps/s); DiffMPC students with DAgger ([2611.25197](https://arxiv.org/abs/2611.25197), 18 Nov); Argus ([2611.37876](https://arxiv.org/abs/2611.37876), 27 Nov); Pisco Sour ([2611.37909](https://arxiv.org/abs/2611.37909), 27 Nov); CL4AD ([2608.22549](https://arxiv.org/abs/2608.22549), 23 Aug, GPUDrive with PufferLib config: 99% success a billion steps earlier, −77% wall-clock) | arXiv | Driving self-play, reward hacking, per-step feasible action grids and curricula. TerraTransfer++ ([2610.30319](https://arxiv.org/abs/2610.30319)) only cites PufferDrive. | Low |
| SEER ([2611.07996](https://arxiv.org/abs/2611.07996), 5 Nov); JAXtari ([2610.23650](https://arxiv.org/abs/2610.23650), 16 Oct); HPNAS-RL ([2610.36882](https://arxiv.org/abs/2610.36882), 27 Oct) | arXiv | Event-driven env runtime, GPU Atari, and joint NAS+HPO in a driving simulator. | Low |

NetHack+ (above) is also integrated into PufferLib. One of its references is an X post by a PufferLib contributor (14 Sep 2026) claiming an RL result beyond AutoAscend's NetHack challenge score; that post was not read.

## Other card games: neural agents reach search parity, and only DraftFM encodes cards purely by content

The card-game papers are the best external evidence for your architecture choices:
- A faithful simulator plus PPO reached the top of a live Hearthstone Battlegrounds ladder.
- A pure-transformer PPO agent tied a top search bot in a deck-building game.
- The one roguelike-deckbuilder paper (Balatro) got tactics right but stalled on run-level strategy.

One tempting generalisation, that card encoders are moving from card IDs to content features, holds only for DraftFM. Balatro's encoder uses per-card identity embeddings plus attributes, and the Tales of Tribute agent uses 64-dim card embeddings plus a weighted-win-rate feature ([HTML](https://arxiv.org/html/2612.18784v1)). LoCM (unsound search), PokaiTrainer, the Pokémon model-placement study and the GuanDan shaping study appear in earlier sections.

**Reinforcement Learning for the Game of Balatro: A Fast Simulator and Two-Policy Training Approach** · Ajay Vikram Periasami, Anjaneya Gupta et al. · [arXiv 2610.39049](https://arxiv.org/abs/2610.39049) · v1 28 Oct 2026 · EXAG 2026 · **High**

*Paper:*
- **Simulator:** a high-throughput Rust simulator, automatically state-diffed against the live client via BalatroBot, with per-step legal-action masking over an action space of about 3,000.
- **Policies:** a tactical "blind" PPO policy and a strategic shop policy share state and act in disjoint phases, with per-agent reward routing (Ray RLlib multi-agent PPO).
- **Encoder:** a UniversalCardEncoder combining a per-card identity embedding with suit, rank, enhancement, edition, seal and relational features.
- **Shop shaping:** a joker-growth bonus and an interest-tier preservation penalty.
- **Baselines:** single-agent baselines oscillated between greedy and hoarding modes and did not stably clear the **first** blind.
- **Joint run:** clears the first blind over 99% of the time but plateaus at a mean maximum ante of **3 of 8**.
- **Training setup:** a typical run used only 4 env runners × 11 environments feeding one A5000 learner ([HTML](https://arxiv.org/html/2610.39049v1)).

*Apply (inference):* This is the closest published analogue to your stack, and your run-level PPO plus combat MCTS is likely already past it. Its reusable ideas:
- **Simulator validation:** state-diff the engine against the live game through your mod.
- **Diagnostic:** a greedy-versus-hoarding oscillation means the economy layer is failing.
- **Shaping caution:** dense shaping such as a deck-size or relic-count bonus can bias deck composition.

**Build, Don't Play: Self-Improving LLM Research Agents Develop a Hearthstone Battlegrounds AI That Rivals Top Players** · Changlian Ma, Limin Wang · [arXiv 2610.33845](https://arxiv.org/abs/2610.33845) · v1 24 Oct 2026 · **High**

*Paper:* Six LLM research agents share memory across three loops: training (minutes), research (hours) and the live ladder (days). They built TavernGym, a full-content reproduction of the game, and a PPO-trained TavernAgent.
- **Ladder:** rating rose from about 6,000 to about 15,000. Over the last 20 records the agent averaged placement 1.60 with 80% firsts, against 2.34 and 59% for the server's ten top-ranked humans.
- **TavernBench** (960 tasks in 40 scenarios): the agent answers 91% against at most 63% for LLMs, in 0.03 s against up to 26 s.
- **Within a 1 s live-turn budget:** it keeps 90%, and no LLM exceeds 26%.

The code is announced at github.com/MCG-NJU/AutoTavern ([abs](https://arxiv.org/abs/2610.33845)).

*Apply (inference):* This validates your split: LLMs write the simulator and tooling, and a fast neural policy plays. A benchmark of expert decisions scored by accuracy and latency is a cheap regression suite for the run policy and the advisor.

**DraftFM: A FoundationModel for Day-Zero Drafting in Magic: The Gathering** (sic; arXiv title) · Brian Ward · [arXiv 2608.19568](https://arxiv.org/abs/2608.19568) · v1 20 Aug 2026 · **High**

*Paper:* DraftFM is a 1.6M-parameter discrete-choice policy that scores the cards in the current pack given the drafted pool and the draft state.
- **Card representation:** each card is a frozen 775-dim vector (391 structured features plus a 384-dim rules-text embedding) with **no card or set identity**.
- **Data:** of 169.9M picks across 32 sets, 149.5M from 29 sets were used for fitting. BRO, FDN and MSH (12.57M picks) were withheld whole as development sets, also used to choose model width.
- **Accuracy:** top-1 agreement on those sets is **50.8% / 60.4% / 56.7%**, against about 7% chance at the opening pick.
- **Pre-registered test:** a sealed pre-release ranking of a new set agreed with six expert reviewers about as much as they agree with each other ([HTML](https://arxiv.org/html/2608.19568v1)).

*Apply (inference):* Score card rewards and shop items from content features (cost, type, keywords, a text embedding) conditioned on the deck and run state, trained as a softmax over the offered options. A ranker built this way survives patches and new cards. Heed their own caveat: the withheld sets were also used for model selection, so this is not a never-inspected holdout.

**A Transformer-Based Architecture for Reinforcement Learning in Tales of Tribute** · Dominik Budzki, Jakub Kowalski · [arXiv 2612.18784](https://arxiv.org/abs/2612.18784) · v1 11 Dec 2026 · IEEE CoG 2026 auxiliary paper #342 · **Medium**

*Paper:* The agent, "Vei", is a transformer over embedded game state and legal-action tokens, trained with PPO against an opponent pool. Over 1,000 games each it scored **50.0%** against SOISMCTS (TOTAIC 2024 3rd place), 67% against MCTSBot and 72% against BeamSearchBot. The prior neural agent ToT-BoT scored 24.36% against SOISMCTS ([HTML](https://arxiv.org/html/2612.18784v1)).

*Apply (inference):* Scoring legal actions as tokens handles card × target and shop slots without a fixed head. Search parity from a pure policy suggests your MCTS budget is cuttable once the prior is strong; test that at your budget.

**Field-Time Transformers: Universal Model Architecture for Imperfect-Information Games by Structured Attention** · Zhiyuan Fan, Gabriele Farina · [arXiv 2611.35759](https://arxiv.org/abs/2611.35759) · v1 26 Nov 2026 · **Medium**

*Paper:* The model treats the observation history as a grid of fields × time, attending across the fields of each observation and along each field's history, and reads each action from its field. It needs one forward pass per decision and is trained with VRPO.
- **Hanabi (2–5 players):** scores 24.78 / 24.96 / 24.95 / 24.86. In 5-player Hanabi the perfect-game rate rose from **58.05%** (Ataraxos with test-time improvement) to **88.80%**.
- **Other games:** it also beat the released DouDizhu and GuanDan agents, and scored above 0.5 against a reimplemented Obscuro in Dark Chess.
- **Ablation:** the architecture ablation covers only 2- and 3-player Hanabi ([HTML](https://arxiv.org/html/2611.35759v1)).

*Apply (inference):* A combat state is naturally fields (hand slots, piles, each enemy's intent and powers, player powers) evolving over turns. A field × time encoder is a candidate replacement for flat encoders in the value, ranker and prior nets.

**Mixed Canonical League Play for Skat: A Network-Agnostic Policy Framework with a Search Player as Teacher, Examiner, and Benchmark** · Stefan Edelkamp, Marcel Petráň · [arXiv 2612.10070](https://arxiv.org/abs/2612.10070) · v1 6 Dec 2026 · **Medium** · *[abstract-level]*

*Paper:* A small PPO card-play net is behaviour-cloned on **27M decisions** of the search-based Fox player. It is then league-trained against self-play, Fox and frozen snapshots, with periodic Fox examinations, and suits are canonicalised to reduce symmetry. The policy surpasses its teacher and wins the paired aggregate against full-search Fox.

*Apply (inference):* This is your MCTS → policy pipeline with the search player kept as opponent and examiner. The canonicalisation step argues for order-invariant hand and pile encodings.

**Text Is the Bottleneck: A Small-Scale Replication of LLM Game Playing in Riichi Mahjong** · Mingge Xu · [arXiv 2610.34791](https://arxiv.org/abs/2610.34791) · v1 26 Oct 2026 · **Medium-Low**

*Paper:* On matched data, a 2.6M-parameter conv encoder agrees with the strong Mahjong AI Mortal on **80.6%** of decisions, above every ≤2B text-prompted LLM (best 77.8%). A 4.9M-parameter transformer trained on 1.71M decisions reaches 94.7% agreement and parity with Mortal.

*Apply (inference):* For tactical card decisions, distil into small structured ONNX nets; do not put a text LLM in the loop.

**Introducing the Dominion Learning Environment for Stochastic Long-Horizon Combinatorial Reinforcement Learning** · Timo Bertram · IEEE CoG 2026 regular paper #138 (1–4 Sep 2026) · no arXiv version · **Watch** · *[listing-only]*

*Paper:* Only the title, author and track are confirmed ([CoG 2026](https://cog2026.org/acceptedpapers)).

*Apply (inference):* If it is released, it is the nearest external deck-building benchmark for card-pick and deck-composition methods.

**Lower-relevance card-game papers**

| Paper | arXiv · v1 | Result | Rating |
|---|---|---|---|
| Alpha-Kitten (Exploding Kittens) — Karthik Ragunath Ananda Kumar | [2611.40291](https://arxiv.org/abs/2611.40291) · 30 Nov · *[abstract-level]* | 186 actions, ±1 terminal reward. Open LLMs with the same state lose 8.5:1 and 6.5:1. A distilled mixture of diverse teachers is weaker than its best teacher; distilling from one algorithm's checkpoints works better. | Low-Medium |
| One Agent, Many Teams: Pokémon VGC Doubles from Human Replays — Xin Li | [2612.12357](https://arxiv.org/abs/2612.12357) · 8 Dec · *[abstract-level]* | BC then PPO. Holding a team out of cloning barely matters, but RL coverage sets strength. | Low-Medium |
| Inner-Learning: From Hand-Coded Beliefs to Declarative Knowledge (Skat) — Stefan Edelkamp | [2610.38304](https://arxiv.org/abs/2610.38304) · 28 Oct | Hand-coded inference rules turned into a declarative DSL; belief-based play hands over to exact solving. Numbers not verified. | Low |
| CardKS — Lin et al. | [2612.18124](https://arxiv.org/abs/2612.18124) · 11 Dec | Residual hand-structure search plus PPO in GuanDan and DouDizhu. | Low |
| Outbidding and Outbluffing Elite Humans: Liar's Poker — Dewey et al. | [2612.09196](https://arxiv.org/abs/2612.09196) · 5 Dec · NeurIPS 2026 | R-NaD. | Low |
| BluffJAX — Reddi, Peters, D'Eramo | [2610.07686](https://arxiv.org/abs/2610.07686) · 6 Oct | JAX imperfect-information card games. | Low |
| Game-Agnostic Value Functions through Automatic JSON Feature Extraction — Nguyen, Perez-Liebana | [2608.30056](https://arxiv.org/abs/2608.30056) · 30 Aug · CoG aux #384 | Value functions from JSON-tokenised states with one-step lookahead, on six tabletop games. | Low |
| Graph-based Game Evaluation in Auto Battler Games — Cai, Sun | [2612.25991](https://arxiv.org/abs/2612.25991) · 16 Dec | Teamfight Tactics balance analysis. | Low |
| Hanabi conventions: The Convention Gap ([2609.11489](https://arxiv.org/abs/2609.11489), 10 Sep; retitled in v4); Do LLMs Act on What They Know? ([2610.08129](https://arxiv.org/abs/2610.08129), 6 Oct); What and Where in … Conventions ([2610.20205](https://arxiv.org/abs/2610.20205), 14 Oct); Coding Agents Are Zero-Shot Coordinators ([2611.37528](https://arxiv.org/abs/2611.37528), 27 Nov) | arXiv | Cooperative-convention measurement and coordination. | Low |
| CoG 2026, no arXiv version *[listing-only]*: Evaluation of PIMC Tree Search in Imperfect-Information Games (Ravichandran, Goodman, Lucas; aux #366); Privileged Critics Improve Bridge Bidding Agents Trained with PPO and Self-Play (Botao Hu, Qi Zhang; aux #411); Intent-Belief Multi-task Transformer for BC in Mahjong (Yokoyama et al.; regular #125, best-paper nominee) | [CoG list](https://cog2026.org/acceptedpapers) | Contents unread. The Bridge title is a second card-game data point for item 1 of the shortlist. | Low-Medium |

## LLMs build, label and phrase; they still lose at playing

Across the LLM papers the pattern holds:
- **Where LLMs help:** writing code, producing labels and phrasing advice.
- **Where they fail:** choosing actions. In the papers above, no LLM exceeds 26% on TavernBench within a 1 s budget, open LLMs lose Exploding Kittens 8.5:1, and a 2.6M-parameter CNN beats every small text LLM at Mahjong. Below, frontier models score 26–34% on held-out trap pairs, which is below chance.

For your stack that means three uses. Offline, an LLM can evolve your search code. It can serve as a judge trained on engine labels. In the advisor, it should be the phrasing layer over decisions that code has already made and checked.

**Modular Discovery of General Game-Playing Algorithms with Large Language Models** · Zun Li, John Schultz, Marc Lanctot, Daniel Hennes · [arXiv 2609.33115](https://arxiv.org/abs/2609.33115) · v1 27 Sep 2026 · **High**

*Paper:* An AlphaEvolve-based system, from Google DeepMind, co-evolves C++ search mechanisms with game-specific heuristics, including prior policies and value estimators. The discovered mechanisms reach top-tier AlphaRank / Soft Condorcet ratings against **15 MCTS baselines across 400+ environments**, including games with PPO-trained policy-value nets. They generalise to unseen games. Leave-one-out ablations show mixed effects on symbolic tiers ([HTML](https://arxiv.org/html/2609.33115v1)).

*Apply (inference):* Your Rust combat MCTS plus a fixed seed suite is a cheap fitness function. Let an LLM loop propose variants (selection rule, chance-node handling, leaf weighting of HP loss versus turns-to-kill, move-ordering priors) and keep the ones that win more or preserve more HP. The output is plain code, so play-time latency is unchanged.

**Rome Wasn't Built in One Turn: Replay-Grounded Reward Signals for Long-Horizon Freeciv Agents** · Yanchen Liu, Xinyu Che et al. (9 authors) · [arXiv 2610.41264](https://arxiv.org/abs/2610.41264) · v1 30 Oct 2026 · **High**

*Paper:* Across eight strategy games, the higher-scoring position led to the worse outcome in **8–68%** of position pairs ("scoreboard traps").
- **Labels and judge:** CivHarness saves, branches and replays states to label pairs by real outcomes, and CivTelescope is a pairwise LLM judge trained on those labels.
- **Accuracy on trap pairs:** the judge is 1.3–2.0× more accurate than off-the-shelf LLMs. Five frontier models scored **26–34%** on held-out trap pairs, below chance.
- **Training:** as a dense reward it beat end-of-game reward by 77% (8.94 points) in the mid-game setting. Over full 120-turn games, a hybrid that starts sparse and shifts to the judge scored best ([HTML](https://arxiv.org/html/2610.41264v1)).

*Apply (inference):* Your "scoreboard" proxies are HP, gold, deck size and the ranker's immediate score. Label same-seed branch pairs (pick A vs pick B) by downstream win rate or floor reached. Train the ranker or value net pairwise on those labels, and use it as an annealed dense reward for PPO. No LLM is needed; a small net does the same job, and the paper's own numbers say not to trust an off-the-shelf LLM as a judge of deck quality.

**TactiNavi: Serving and Revising an LLM Game Coach with Explicit Strategy Conditions** · Qi Liu et al. (12 authors) · [arXiv 2611.04772](https://arxiv.org/abs/2611.04772) · v1 3 Nov 2026 · **High** (advisor)

*Paper:* An offline compiler turns versioned game evidence and expert guidance into strategy packages with explicit preconditions. At serving time these are evaluated as three-valued conditions over structured player state; a missing field yields "unknown".
- **Evaluation:** 1,122 logged turns in a commercial open-world game.
- **Correctness:** 57.9% → **82.0%**; misapplication under changed state fell from 18.1% to 10.4%.
- **Verification and latency:** trace-based claim verification reached 86.4% precision at a 2.07 s median latency.
- **Release process:** an unchanged-system rerun recovered 38.4% of failing turns, and only 1 of 15 shipped revision units passed the release checks in retrospect.

*Apply (inference):* Store advice as version-tagged packages with code-checked conditions over engine state, for example "take X if block sources < N in act 1". Invalidate packages on patches, and check LLM claims such as "this kills next turn" against MCTS traces before display.

**State-Grounded Conditioning: Wrapping User-Facing LLM Agents Where Direction Depends on Live State (SGC)** · Qi Liu, Xiaoyang Yuan et al. (TactiNavi team) · [arXiv 2609.27606](https://arxiv.org/abs/2609.27606) · v1 23 Sep 2026 · **Medium-High** · *[abstract-level]*

*Paper:* SGC moves state-dependent control into rule kernels over structured state slices. On 200 sessions of an in-game coaching agent, against a production tool-use agent:
- first-token latency fell from 6.1 s to **1.5 s**;
- turn-level grounded accuracy rose from 61.1% / 69.8% to **96.7%**;
- session-level accuracy rose from 20.0% / 26.5% to **83.5%**.

*Apply (inference):* This confirms the TactiNavi recipe. Code decides the direction of advice from engine state and MCTS/PPO outputs; the LLM writes the sentence. The latency fits between-combat advice.

**Up and Down the Abstraction Ladder: Code-Based Skills for Language Agents** · Cupiał, Tuyls et al. · [arXiv 2609.31076](https://arxiv.org/abs/2609.31076) · v1 25 Sep 2026 · **Medium-High**

*Paper:* CodeHack is an open library of Python skills for NetHack and MiniHack.
- **Zero-shot:** skills nearly triple game progression over primitives and cut per-episode inference cost by 86%.
- **With RL:** skill-based agents show a 7.2× larger average gain in dungeon level.
- **Limits:** the library is hand-designed and incomplete, and results are far from solving NetHack.

*Apply (inference):* Any LLM planner or advisor should call tools such as "solve this combat with MCTS", "rank these rewards" and "plan a path to the boss", not card-level actions.

**A Game-Integrated On-Device Gaming Assistant** · Dominik Jeurissen, Ji-Eun Lee, Ram Rangan, Duygu Çakmak · [arXiv 2612.04595](https://arxiv.org/abs/2612.04595) · v1 2 Dec 2026 · **Medium** · *[abstract-level]*

*Paper:* A small on-device LLM uses two tools: retrieval over developer documentation and game data, and a game-state query. It was built for Total War: Pharaoh and evaluated on 336 questions, where the full system beat its ablations in most categories. The abstract gives no headline numbers.

*Apply (inference):* This is a blueprint for the mod: an engine-state tool, a card/relic retrieval tool and a local model to keep cost and latency down.

**Learning to Coach for Experiential Learning (L2C)** · Chen, Ye et al. · [arXiv 2609.15851](https://arxiv.org/abs/2609.15851) · v1 14 Sep 2026 · **Medium**

*Paper:* An RL-trained LLM coach compresses a frozen actor's earlier attempt into guidance, rewarded by the correctness of the guided second attempt. It beats self-refinement and an untrained coach on math and on the text games FrozenLake and Sokoban (TextArena). On math, more coaching iterations beat doubling the actor's decoding budget at every model size, and the coach transfers out of distribution.

*Apply (inference):* A post-run "what went wrong" advisor can be rewarded by replaying the seeded run with its guidance applied.

**RLVR Makes Agents Win More, but Not Necessarily Reason More Reliably** · Wenhao Lu, Josua Spisak, Jae Hee Lee, Stefan Wermter · [arXiv 2612.06002](https://arxiv.org/abs/2612.06002) · v1 3 Dec 2026 · EACL 2027 · **Medium**

*Paper:* Higher-reward trajectories do not have more reliable reasoning traces. Reliability declines in later turns even in successful trajectories, and agents keep stale beliefs after failed actions (Qwen2.5 3B/7B and a 3B VLM; seed variance not estimated).

*Apply (inference):* An LLM's win rate does not certify its explanations. Verify advisor explanations against engine facts.

**CivBench: A Long-Horizon Benchmark for Tool-Mediated Agents in Civilization VI** · Austin Tudor David Andrews, Liam Wilkinson et al. · [arXiv 2609.02459](https://arxiv.org/abs/2609.02459) · v1 2 Sep 2026 · **Medium**

*Paper:* 76 MCP tools and 300+-turn episodes, with 23 runs over four model families.
- **Monitoring:** agents checked victory progress every 30–75 turns, although the playbook said every 20.
- **Plan execution:** plans were executed within ten turns only 48.2–65.8% of the time.
- **Unseen defeats:** 8 of 20 detectable defeats (7 of 20 in v1) had no query in the warning window.

*Apply (inference):* Exposing the engine through MCP tools is cheap, but enforce any LLM run plan in code, or measure its plan-execution rate.

**Lower-relevance LLM papers**

| Paper | arXiv · v1 | Result | Rating |
|---|---|---|---|
| Learning In-Context Adaptivity through Continual Gameplay — Jiale Liu, Zun Li, John Schultz | [2611.21710](https://arxiv.org/abs/2611.21710) · 16 Nov | A "memory-doing gap": models write accurate opponent notes but don't exploit them. Qwen3.5-9B with SFT then RL matches frontier models over 35 poker opponents. | Medium-Low |
| SpeedrunBench — Yoshinari Fujinuma et al. | [2610.08076](https://arxiv.org/abs/2610.08076) · 6 Oct | 9 games. Opus 5 needs about 4.0× the world-record frames to reach Badge 1 in Pokémon Blue, and agents barely improve given a working slow route. LLMs are poor optimisers of an existing plan. | Medium-Low |
| PEARL (RAG gameplay support) — Jiahong Li et al. | [2609.13718](https://arxiv.org/abs/2609.13718) · 12 Sep · *[abstract-level]* | N=10 players. 5 of 10 minimised or abandoned the agent; proactive, generic help frustrated players. Make advice on-demand and specific. | Low-Medium |
| SAGE — Zhiwei Chen et al. | [2609.34342](https://arxiv.org/abs/2609.34342) · 28 Sep | Anchors on a Nash policy and lets the LLM propose bounded deviations. Non-negative payoff against 5/10, 8/10 and 8/10 opponents. Token counts unverified. | Low-Medium |
| AttnSR — Mengsong Wu et al. | [2611.07932](https://arxiv.org/abs/2611.07932) · 5 Nov | Attention-derived step rewards: ALFWorld 91.2% → 97.1%, 29.9% fewer ScienceWorld interactions. | Low-Medium |
| When LLM Meets Tree Search (survey) — Jiaqi Wei, Xiang Zhang et al. | [2608.30395](https://arxiv.org/abs/2608.30395) · 31 Aug · EMNLP 2026 | Design space and compute-reporting standard for LLM + search. | Low-Medium |
| Coding4Games — Shifang Zhao et al.; PlayScriptBench — Yao Tong et al. | [2611.31974](https://arxiv.org/abs/2611.31974) · 24 Nov; [2611.27741](https://arxiv.org/abs/2611.27741) · 20 Nov | Benchmarks for LLM-written, frozen game-playing programs. | Low-Medium |
| Yimao — Chengshuo Zhai et al. | [2612.19732](https://arxiv.org/abs/2612.19732) · 12 Dec | Goal-tree agent. AppWorld 85.6%, Terminal-Bench 2.0 56.2%, 88.9 active MUD hours; BALROG 35.9% (one of five benchmarks). | Low |
| VISTA: A Visual Harness for Reasoning in an Interactive World — Qiushi Han, Keya Hu et al. | [2610.02200](https://arxiv.org/abs/2610.02200) · 1 Oct | Claude Opus 5.0 on ARC-AGI-3: RHAE 40.68 → 100.00, all 25 public games, with 57.4% fewer actions than first-time humans. | Low |
| SPADE — Bo Liu, Simon Yu et al. | [2608.19197](https://arxiv.org/abs/2608.19197) · 19 Aug | One LLM designs executable environments and reasons in them: +5.3 at 30B on 8 held-out benchmarks. | Low |
| GameStation ([2612.05164](https://arxiv.org/abs/2612.05164)); Schedule, Rank, Profile ([2611.28368](https://arxiv.org/abs/2611.28368)); Learn2Play Bench ([2610.08215](https://arxiv.org/abs/2610.08215)); XiangqiBench ([2610.02425](https://arxiv.org/abs/2610.02425)) | arXiv | LLM game benchmarks and rating methods. | Low |

## What the window did not deliver

**Domain.** Apart from Balatro and the excluded own-game papers, nothing in the window covers a single-player roguelike deckbuilder. Nothing covers Monster Train, Inscryption, Ascension, Star Realms, Legends of Runeterra or MTG/Hearthstone constructed deck building. Dominion appears only as a CoG title. There is no synergy-graph or quality-diversity deck-optimisation work.

**Search.**
- **AlphaZero family:** no arXiv paper on Stochastic MuZero or afterstate AlphaZero (only the OpenReview RSZ), no Gumbel Stochastic MuZero, and no Sequential Halving variant for trees.
- **Small budgets:** no policy-improvement guarantee at 2–32 simulations, and I_opt failed to beat the baseline at 8–24.
- **Action spaces:** no progressive-widening or MCTS work for large compositional discrete actions such as card × target.
- **PPO prior + MCTS:** no controlled study of a PPO policy as an MCTS prior in a stochastic single-player game; LoCM and Pokémon are two-player.
- **Learned dynamics:** no EfficientZero, LightZero, Sampled MuZero or MuZero Unplugged successor.

**PPO.**
- **Classification critics:** no HL-Gauss or two-hot value loss tested inside PPO on games.
- **Advantage estimation:** no new general GAE replacement on Atari, Procgen or Craftax, and no async/V-trace PPO study on games.
- **Exploration:** no entropy schedule for discrete PPO.
- **Domain of evidence:** almost every critic paper is an LLM paper.
- **Architecture:** no game-agnostic set or pointer architecture paper; only the VISTA pointer net, the Tales of Tribute transformer and FTT.

**Long-horizon.** No offline RL or BC from NetHack/Craftax logs. No NetHack RL-from-scratch paper; there is only the unread X post. No DreamerV3-style follow-up on Crafter or Craftax.

**PufferLib.** No card or turn-based use, no PyO3 or Rust integration, no ablation of the 5.0 changes, and no comparison of Protein against other tuners.

**LLM.**
- **Fine-tuning:** no LLM RL-fine-tuned on a shuffled-deck single-player game.
- **LLM priors in search:** no LLM prior inside MCTS that beats a trained net.
- **Distillation:** no distillation of an LLM agent into a small policy.
- **Unseen entities from text:** no RL generalisation to unseen entities from their text. DraftFM is the only in-window example of text-conditioned card representations, and it is supervised.

**Coverage limits.**
- **arXiv sweeps** matched abstracts only, so body-only mentions are missed.
- **OpenReview (ICLR 2027)** was searched only by keyword.
- **Not searched:** AAAI 2027, the full AIIDE/EXAG lists and IEEE Xplore.

## Just before the window

| Item | First released | Why it is still worth knowing |
|---|---|---|
| Compiled Agency: Coding Agents as Game AI Researchers ([2609.18996](https://arxiv.org/abs/2609.18996)) | v1 17 Jul 2026 (the 2609 ID misleads) | Coding agents doing game-AI research, from a roguelike to StarCraft II. |
| CAST: Game Solvers as Turn-Level Teachers ([2607.25308](https://arxiv.org/abs/2607.25308)) | 28 Jul 2026 | Solver state-value deltas as per-turn credit on top of GRPO: an MCTS-as-teacher recipe. |
| Predicting Drafted Deck Strength for MTG ([2607.04782](https://arxiv.org/abs/2607.04782)) | 6 Jul 2026 | Whole-deck value model (DraftEncoder). |
| GAE Falls Short in Imperfect-Information Self-Play (VRPO) ([2605.19235](https://arxiv.org/abs/2605.19235)) | 19 May 2026 | Expected-SARSA(λ) advantage; FTT is trained with it. |
| Particle MCTS ([2605.08982](https://arxiv.org/abs/2605.08982)); 2FFS two-fidelity BAI ([2606.01708](https://arxiv.org/abs/2606.01708)) | 9 May; 1 Jun 2026 | Batched GPU MCTS; mixing cheap and expensive leaf evaluations. |
| Ataraxos ([2511.07312](https://arxiv.org/abs/2511.07312)) | Nov 2025 (Nature, 30 Sep 2026) | Policy-value net plus belief sampler plus test-time search. |
| PufferLib 4.0 ([releases](https://github.com/PufferAI/PufferLib/releases)); Automatic Generation of High-Performance RL Environments ([2603.12145](https://arxiv.org/abs/2603.12145)); HASE ([2604.27162](https://arxiv.org/abs/2604.27162)) | Apr; 12 Mar; 29 Apr 2026 | MinGRU and 15M SPS claims; verifying fast re-implementations (incl. Rust) against a reference; a zero-copy pinned-memory bridge to PyTorch. |
| Power Mean Estimation in Stochastic Continuous MCTS ([2609.06489](https://arxiv.org/abs/2609.06489)) | arXiv v1 6 Sep 2026, but an ICML 2025 paper | Not new work. |

Excluded by scope (specific to your own game): [2611.31076](https://arxiv.org/abs/2611.31076), [2612.14299](https://arxiv.org/abs/2612.14299), [2611.12088](https://arxiv.org/abs/2611.12088), [2611.37737](https://arxiv.org/abs/2611.37737), [2610.12596](https://arxiv.org/abs/2610.12596).

## Conclusion

The window's best ideas exploit cheap, exact branching, which most of these authors lacked and you already have. What they approximated with learned machinery, your engine can compute exactly:
- **afterstates** instead of WM-PPO's world model;
- **outcome sets** instead of sampled chance (PokaiTrainer);
- **critic fidelity** checked against MC rollouts (SP³O, Fidelity-Resolution);
- **attribution** from same-seed counterfactuals, instead of EWM's LLM explainer or the replay labels in Rome;
- **restarts** from saved states (NetHack+, Anchor-and-Harvest, CounterPlay).

The learned substitutes these papers needed (world models, LLM explainers, belief samplers) are mostly dead weight for you.

The bigger risk is measurement, not method. Several of the most useful papers are about evaluation failures:
- offline accuracy that did not predict in-search value, and post-decision leakage (Pokémon);
- in-sim gains that came from re-rolling chance (Branch-and-Commit);
- shaping that failed pre-registered replication (GuanDan);
- argmax versus sampled action rules (ProcGen audit);
- Elo that extrapolates where return does not (scaling laws);
- random search that matches AutoRL (Tuning the Tuner);
- a repeated evaluation that flipped 2 of 10 results (SuperZero).

The sensible order is therefore:
1. **Instrument first:** search evaluated with the RNG fixed, critic flatness against MC rollouts, value–outcome rank correlation, and a multi-seed Elo panel.
2. **Then change the critic.**
3. **Then change the search.**

Otherwise you will not be able to tell which of these papers' gains are real on your game.
