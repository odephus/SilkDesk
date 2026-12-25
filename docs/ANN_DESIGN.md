# Future offline ANN behavior experiment (design only)

The present behavior system remains the deterministic, anatomically bounded species-specific simulation. This is a research direction, not a claim that the spider has a real brain, IQ, emotions, understanding, or self-directed access to the computer.

## A bounded learned policy

Train a tiny offline feed-forward network or temporal model using reproducible **synthetic simulation trajectories**, not recordings of a user's desktop. Example: a separate small MLP for each species with 12–20 normalized scalar inputs, two hidden layers of 16/8 units, and 6–10 bounded action logits. Prefer a small, documented inference representation (e.g. a few KB of quantized weights) embedded in the executable. Compare against the existing deterministic policy under fixed random seeds.

Inputs may include simulated energy/hunger, trust/stress, relative target distance and speed quantized into abstract simulation features, footing, rest duration, thread tension, food readiness, web progress and current action. Outputs may **rank simulated intentions** such as rest, explore, groom, stalk, retreat, weave or repair; they must not issue OS commands, coordinates, input events, or arbitrary code.

No OS screen content, screenshots, app/window titles, file contents, network traffic, key states, raw cursor movement history, biometric signals, account details or other personal data are inputs or training targets. Simulated trajectories should be generated in a CPU-only test harness within abstract world bounds. Do not train autonomously on actual desktop use, and do not persist neural observation histories from use.

## Deterministic safety envelope

- Allowed action masks are enforced outside the model. Species biology, energy floors, rest/feeding cooldowns, load/strain limits, monitor bounds, collision and input/consent checks remain deterministic.
- If any feature/logit is non-finite, outside limits, unavailable, or uncertain, fall back to the current rule-based behavior. Never allow the learner to bypass physical constraints.
- Real pointer movement is not a feature of this beta. The food-placement picker, temporary web-touch input, application/window controls and all disk/network operations remain entirely outside inference. A learned action can animate a simulated spider only.
- Separate preference toggles from learned state. Weights only ship after review; no background download, update, telemetry or online learning. No elevated privileges.
- Validate deterministic fallback and extreme inputs, stability of gait/physics, low inference budget, species-specific action realism, and regressions in consent and UI. Keep the current deterministic policy as default until controlled tests show a genuine improvement.

Possible staged experiment: generate synthetic trajectories, train/classify intentions offline, evaluate held-out seeds under identical environmental states, compare the existing policy, and enable the model only as an explicitly optional simulation feature. This note does not implement ANN inference.
