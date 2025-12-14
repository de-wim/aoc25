pos = 50
zeros = 0

with open('input/1.txt', 'r') as input:
    for l in input.readlines():
        move = int(l.replace('R', '').replace('L', '-'))
        print('moving %s' % move)
        full_rotations = abs(move) // 100
        sign = move / abs(move)
        print(' - full rotations %s' % full_rotations)
        offset = move - (sign * full_rotations * 100)
        start = pos
        pos = pos + offset
        zeros += full_rotations
        if start != 0 and (pos > 99 or pos <= 0):
            print(' - another rotation ending at %d' % pos )
            zeros += 1
        pos %= 100
        print(' - ending at %d' % pos)
        print(' - visited zero %d times' % zeros)

print(zeros)