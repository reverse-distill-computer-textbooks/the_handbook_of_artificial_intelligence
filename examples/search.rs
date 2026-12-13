use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn search(g: &[Vec<(usize,u32)>], s: usize, t: usize) -> Option<u32> {
    let mut q = BinaryHeap::from([Reverse((0,s))]);
    let mut best = vec![u32::MAX; g.len()];
    best[s] = 0;
    while let Some(Reverse((cost,u))) = q.pop() {
        if cost != best[u] {continue;}
        if u == t {return Some(cost);}
        for &(v,w) in &g[u] {
            let alt = cost + w;
            if alt < best[v] {
                best[v] = alt;
                q.push(Reverse((alt,v)));
            }
        }
    }
    None
}

fn check() {
    let edges: Vec<_> = (0..4).flat_map(|u| (0..4).filter(move |&v|u!=v).map(move |v|(u,v))).collect();
    for mask in 0..4096 {
        let mut g = vec![Vec::new();4];
        let mut d = [[100;4];4];
        for (u,row) in d.iter_mut().enumerate() {row[u]=0;}
        for (i,&(u,v)) in edges.iter().enumerate() {
            if mask >> i & 1 != 0 {
                let w=(i%4) as u32;
                g[u].push((v,w));
                d[u][v]=w;
            }
        }
        for k in 0..4 { for u in 0..4 { for v in 0..4 {
            d[u][v]=d[u][v].min(d[u][k]+d[k][v]);
        }}}
        for (u,row) in d.iter().enumerate() { for (v,&cost) in row.iter().enumerate() {
            assert_eq!(search(&g,u,v), (cost<100).then_some(cost));
        }}
    }
    let g = [vec![(2,9),(1,2)],vec![(2,3)],vec![]];
    assert_eq!(search(&g,0,2), Some(5));
}

fn main() {
    check();
    println!("oracle comparisons: 65536");
    println!("cheapest route cost: 5");
}

#[test]
fn all_small_graphs() {check();}
