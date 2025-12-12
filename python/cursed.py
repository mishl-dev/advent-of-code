import re as regex
import sys

# increase recursion and integer string limits
sys.setrecursionlimit(10000000)
sys.set_int_max_str_digits(10000000)

s = open('inputs/2025/day06.txt').read()

# [Width, Height, P1_Sum, P2_Sum, Mask]
S = [0, 0, 0, 0, '']

# int conversion map
D = {'0':0, '1':1, '2':2, '3':3, '4':4, '5':5, '6':6, '7':7, '8':8, '9':9}

# string to int
I_ = lambda x: (lambda c: [c.__setitem__(0, c[0]*10 + D[m.group()]) for m in regex.finditer(r'[0-9]', x)] and c[0] * (-1 if '-' in x else 1))([0])

# arithmetic operations
CALC = lambda a, b, op: (a + b) if op == '+' else ((a * b) if op == '*' else ((a - b) if op == '-' else ((a // b) if op == '/' else (a % b))))

# determine width and height
regex.sub(r'([^\n]+)', lambda m: (
    S.__setitem__(0, (m.end()-m.start()) if (m.end()-m.start()) > S[0] else S[0]),
    S.__setitem__(1, S[1] + 1)
) and '', s)

# build grid
L = []
regex.sub(r'([^\n]+)', lambda m: L.append(m.group().ljust(S[0])) or '', s)

# build column mask
regex.sub(r'.', lambda m_c: (
    (lambda col_acc: 
        # build column string
        (regex.sub(r'.', lambda m_r: col_acc.__setitem__(0, col_acc[0] + L[m_r.start()][m_c.start()]) or '', '1' * S[1]) or True)
        # update mask based on if column is empty or not
        and S.__setitem__(4, S[4] + ('x' if regex.match(r'^\s*$', col_acc[0]) else 'o'))
    )([''])
) and '', '1' * S[0])

# calculate solutions
regex.sub(r'(o+)', lambda m_g: (
    # extract operator from last line
    (lambda op: [
        # horizontal logic
        (lambda p1_acc: 
            # iterate rows (excluding last operator line)
            (regex.sub(r'.', lambda m_r: (
                (lambda val_str: 
                    (lambda val: 
                        p1_acc.__setitem__(0, val if p1_acc[0] is None else CALC(p1_acc[0], val, op))
                    )(I_(val_str)) if val_str else None
                )(L[m_r.start()][m_g.start():m_g.end()].strip())
            ) and '', '1' * (S[1]-1)) or True)
            and S.__setitem__(2, S[2] + p1_acc[0])
        )([None]),

        # vertical logic
        (lambda p2_acc:
            # iterate columns right-to-left within the group
            (regex.sub(r'.', lambda m_i: (
                (lambda col_idx: 
                    (lambda col_str_acc: 
                        # build column string
                        (regex.sub(r'.', lambda m_r: col_str_acc.__setitem__(0, col_str_acc[0] + L[m_r.start()][col_idx]) or '', '1'*(S[1]-1)) or True)
                        and (
                            (lambda val:
                                 p2_acc.__setitem__(0, val if p2_acc[0] is None else CALC(p2_acc[0], val, op))
                            )(I_(col_str_acc[0])) if col_str_acc[0].strip() else None
                        )
                    )([''])
                )(m_g.end() - 1 - m_i.start())
            ) and '', '1' * (m_g.end() - m_g.start())) or True)
            and S.__setitem__(3, S[3] + p2_acc[0])
        )([None])
    ])(L[S[1]-1][m_g.start():m_g.end()].strip())
) and '', S[4])

print(f"Part 1: {S[2]}")
print(f"Part 2: {S[3]}")