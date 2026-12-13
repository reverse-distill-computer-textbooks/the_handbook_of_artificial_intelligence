"""Bottom-up chart recognition of nonempty a^n b^n."""
from itertools import product

# Nonterminal bit masks.
A, B, S, X = (1, 2, 4, 8)
RULES = ((A,B,S),(A,X,S),(S,B,X))


def accepts(word):
    n = len(word)
    if not n:
        return False
    chart = [[0]*(n+1) for _ in range(n)]
    for i, ch in enumerate(word):
        chart[i][i+1] = {"a": A, "b": B}.get(ch,0)
    for size in range(2,n+1):
        for i in range(n-size+1):
            j = i+size
            for k in range(i+1,j):
                for left,right,parent in RULES:
                    if chart[i][k] & left and chart[k][j] & right:
                        chart[i][j] |= parent
    return bool(chart[0][n] & S)


def check():
    count = 0
    for n in range(11):
        for seq in product("ab",repeat=n):
            word = "".join(seq)
            expect = n > 0 and n % 2 == 0 and word == "a"*(n//2)+"b"*(n//2)
            assert accepts(word) == expect
            count += 1
    assert not accepts("aa?bbb")
    return count


if __name__ == "__main__":
    print(f"checked {check()} strings")
    print(f"aaabbb: {str(accepts('aaabbb')).lower()}; aababb: {str(accepts('aababb')).lower()}")
