type Model = Vec<Vec<[usize; 2]>>;

fn reach(actions: &Model, target: usize, horizon: usize, maximize: bool) -> Vec<u64> {
    let mut counts: Vec<u64> = (0..actions.len()).map(|s| (s == target) as u64).collect();
    for elapsed in 1..=horizon {
        counts = actions.iter().enumerate().map(|(s, opts)| {
            if s == target { return 1 << elapsed; }
            let amounts = opts.iter().map(|[l, r]| counts[*l] + counts[*r]);
            if maximize { amounts.max().unwrap() } else { amounts.min().unwrap() }
        }).collect();
    }
    counts
}

fn replay_policy(actions: &Model, target: usize, h: usize, start: usize, policy: &[Vec<usize>]) -> u64 {
    let mut wins = 0;
    for word in 0..(1usize << h) {
        let mut s = start;
        for (time, row) in policy.iter().enumerate().take(h) {
            if s == target { break; }
            s = actions[s][row[s]][(word >> time) & 1];
        }
        wins += (s == target) as u64;
    }
    wins
}

fn policy_extremes(actions: &Model, target: usize, h: usize, start: usize) -> (u64, u64) {
    // Enumerate action tables in a mixed-radix integer.
    let per_step: usize = actions.iter().map(Vec::len).product();
    let mut result = (u64::MAX, 0);
    for mut code in 0..per_step.pow(h as u32) {
        let mut policy = vec![vec![0; actions.len()]; h];
        for row in &mut policy {
            for (s, action) in row.iter_mut().enumerate() {
                let radix = actions[s].len();
                *action = code % radix;
                code /= radix;
            }
        }
        let score = replay_policy(actions, target, h, start, &policy);
        result = (result.0.min(score), result.1.max(score));
    }
    result
}

fn check() -> usize {
    let mut count = 0;
    for a in 0..9 {
        for b in 0..9 {
            let chain = vec![vec![[a/3,a%3]], vec![[b/3,b%3]], vec![[2,2]]];
            for n in 0..5 {
                let policy = vec![vec![0,0,0];n];
                for start in 0..3 {
                    let expected = replay_policy(&chain,2,n,start,&policy);
                    assert_eq!(reach(&chain,2,n,true)[start],expected);
                    assert_eq!(reach(&chain,2,n,false)[start],expected);
                    count += 1;
                }
            }
        }
    }
    count
}

fn fraction(mut n: u64, mut d: u64) -> String {
    while d>1 && n%2==0 {n/=2; d/=2;}
    if d==1 {n.to_string()} else {format!("{n}/{d}")}
}

fn main() {
    let retry = vec![vec![[0,1]],vec![[1,1]]];
    let stall = vec![vec![[0,0],[0,1]],vec![[1,1]]];
    let examples = [vec![vec![[1,0],[1,2]],vec![[1,0],[0,2]],vec![[2,2]]],stall.clone()];
    for model in examples {
        let target=model.len()-1;
        for n in 0..5 {
            for s in 0..model.len() {
                let (lo,hi) = policy_extremes(&model,target,n,s);
                assert_eq!(reach(&model,target,n,false)[s],lo);
                assert_eq!(reach(&model,target,n,true)[s],hi);
            }
        }
    }
    println!("dtmc_hit_3={}",fraction(reach(&retry,1,3,true)[0],8));
    println!("mdp_hit_3_min={}",fraction(reach(&stall,1,3,false)[0],8));
    println!("mdp_hit_3_max={}",fraction(reach(&stall,1,3,true)[0],8));
    println!("dtmc_replay_cases={}",check());
}
