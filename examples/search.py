from heapq import heappop, heappush

def search(g, s, t):
    queue = [(0, s)]
    best = {s: 0}
    while queue:
        cost, u = heappop(queue)
        if cost != best[u]:
            continue
        if u == t:
            return cost
        for v, w in g[u]:
            alt = cost + w
            if v not in best or alt < best[v]:
                best[v] = alt
                heappush(queue, (alt, v))
    return None

def check():
    edges = [(u, v) for u in range(4) for v in range(4) if u != v]
    for mask in range(4096):
        g = [[] for _ in range(4)]
        d = [[0 if u == v else 100 for v in range(4)] for u in range(4)]
        for i, (u, v) in enumerate(edges):
            if mask >> i & 1:
                w = i % 4
                g[u].append((v, w))
                d[u][v] = w
        for k in range(4):
            for u in range(4):
                for v in range(4):
                    d[u][v] = min(d[u][v], d[u][k] + d[k][v])
        for u in range(4):
            for v in range(4):
                assert search(g,u,v) == (None if d[u][v] == 100 else d[u][v])

if __name__ == "__main__":
    check()
    g = [[(2,9),(1,2)],[(2,3)],[]]
    assert search(g,0,2) == 5
    print("oracle comparisons: 65536")
    print("cheapest route cost: 5")
