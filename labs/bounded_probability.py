"""Exact bounded reachability for small fair-branching Markov models."""
from itertools import product
from fractions import Fraction


def reach(actions, target, horizon, maximize):
    """Return hit counts out of 2**horizon, for every start state."""
    counts = [int(s == target) for s in range(len(actions))]
    for elapsed in range(1, horizon + 1):
        pick = max if maximize else min
        counts = [2**elapsed if s == target else
                  pick(counts[l] + counts[r] for l, r in opts)
                  for s, opts in enumerate(actions)]
    return counts


def replay_policy(actions, target, horizon, start, policy):
    """Enumerate equally probable coin words and replay a fixed policy."""
    wins = 0
    for bits in product((0, 1), repeat=horizon):
        state = start
        for time, bit in enumerate(bits):
            if state == target:
                break
            state = actions[state][policy[time][state]][bit]
        wins += int(state == target)
    return wins


def policy_extremes(actions, target, horizon, start):
    action_ranges = [range(len(opts)) for opts in actions]
    choices = list(product(*action_ranges))
    scores = [replay_policy(actions, target, horizon, start, p)
              for p in product(choices, repeat=horizon)]
    return min(scores), max(scores)


def check():
    tested = 0
    pairs = list(product(range(3), repeat=2))
    for a, b in product(pairs, repeat=2):
        chain = [[a], [b], [(2, 2)]]
        for steps in range(5):
            for start in range(3):
                expected = replay_policy(chain, 2, steps, start, [(0, 0, 0)] * steps)
                assert reach(chain, 2, steps, False)[start] == expected
                assert reach(chain, 2, steps, True)[start] == expected
                tested += 1
    return tested


if __name__ == "__main__":
    retry = [[(0, 1)], [(1, 1)]]
    stall_or_retry = [[(0, 0), (0, 1)], [(1, 1)]]
    examples = [[[(1, 0), (1, 2)], [(1, 0), (0, 2)], [(2, 2)]], stall_or_retry]
    for model in examples:
        target = len(model) - 1
        for n in range(5):
            for start in range(len(model)):
                lo, hi = policy_extremes(model, target, n, start)
                assert reach(model, target, n, False)[start] == lo
                assert reach(model, target, n, True)[start] == hi
    print("dtmc_hit_3=" + str(Fraction(reach(retry, 1, 3, True)[0], 8)))
    print("mdp_hit_3_min=" + str(Fraction(reach(stall_or_retry, 1, 3, False)[0], 8)))
    print("mdp_hit_3_max=" + str(Fraction(reach(stall_or_retry, 1, 3, True)[0], 8)))
    print(f"dtmc_replay_cases={check()}")
