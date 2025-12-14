def solve(digits, count, max_element):
    max_val = -1
    max_idx = -1
    for idx in range(len(digits) - count + 1):
        if digits[idx] > max_val:
            max_idx = idx
            max_val = digits[idx]
            if max_val >= max_element:
                break
    
    result = max_val * 10 ** (count - 1)
    if count > 1:
        result += solve(digits[max_idx+1:], count - 1, max_element)

    return result

def part1(lines):
    sum = 0
    for line in lines:
        digits = [int(i) for i in list(line.strip())]
        first = max(digits[:-1])
        idx = digits.index(first)
        last = max(digits[idx+1:])
        value = first * 10 + last
        print(f"best value for {line.strip()} is {value}")
        sum += value
            
    return sum


def part2(lines):
    sum = 0
    for line in lines:
        digits = [int(i) for i in list(line.strip())]
        value = solve(digits, 12, 9)
        print(f"best value for {line.strip()} is {value}")
        sum += value

    return sum


with open('input/3.txt', 'r') as input:
    print(part2(input.readlines()))