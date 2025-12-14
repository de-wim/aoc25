from math import ceil

def part1():
    sum = 0

    with open('examples/2.txt', 'r') as input:
        ranges = [r.split('-') for r in input.readline().split(',')]
        for r in ranges:
            start, stop = int(r[0]), int(r[1])
            for i in range(start, stop+1):
                stringified = str(i)
                h1 = stringified[:len(stringified) // 2]
                h2 = stringified[len(stringified) // 2:]
                if h1 == h2 and h1[0] != '0':
                    print(f"{stringified} = {h1} + {h2}")
                    sum += i
    return sum

def part2():
    sum = 0

    with open('input/2.txt', 'r') as input:
        ranges = [r.split('-') for r in input.readline().split(',')]
        for r in ranges:
            start, stop = int(r[0]), int(r[1])
            for i in range(start, stop+1):
                stringified = str(i)
                l = len(stringified)
                for count in range(2, l + 1):
                    #print(f'checking {i} in {count} parts')
                    p1 = stringified[:l // count]
                    if stringified == p1 * count:
                        print(f"{stringified} = {p1} * {count}")
                        sum += i
                        break

    return sum

print(part2())