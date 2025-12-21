

def part1(points):
    points = set(points)
    top_left = set()
    bottom_right = set()
    
    # Identify all potential top-left and bottom-right points
    for nx, ny in points:
        print(f"{nx}, {ny}")
        top_left_count = len(top_left)
        top_left = {(x, y) for x, y in top_left if x <= nx or y <= ny}
        should_add = any({True for x, y in top_left if nx <= x or ny <= y}) or len(top_left) == 0
        if should_add:
            top_left.add((nx, ny))
        
        bottom_right_count = len(bottom_right)
        bottom_right = {(x, y) for x, y in bottom_right if x >= nx or y >= ny}
        should_add = any({True for x, y in bottom_right if x <= nx or y <= ny}) or len(bottom_right) == 0
        if should_add:
            bottom_right.add((nx, ny))

    print(f"top left: {top_left}")
    print(f"bottom right: {bottom_right}")

    print(f"max x = {max([x for x, _ in points])}")
    print(f"max y = {max([y for _, y in points])}")

    max_surface = 0
    for x1, y1 in bottom_right:
        for x2, y2 in top_left:
            l = abs(x1 - x2) + 1
            h = abs(y1 - y2) + 1
            max_surface = max(max_surface, l * h)

    return max_surface


def tile_char(reds, whites, x, y):
    if (x, y) in reds:
        return '#'
    if (x, y) not in whites:
        return 'X'
    return '.'

def part2(reds, width, height):
    greens = set(reds)
    for i in range(len(reds)):
        x1, y1 = reds[i]
        if i + 1 < len(reds):
            x2, y2 = reds[i+1]
        else:
            x2, y2 = reds[0]
        if x1 == x2:
            for y in range(min(y1, y2)+1, max(y1, y2)):
                greens.add((x1, y))
        else:
            for x in range(min(x1, x2)+1, max(x1, x2)):
                greens.add((x, y1))

    max_surface = 0
    for x1, y1 in reds:
        for x2, y2 in reds:
            left, right = min(x1, x2), max(x1, x2)
            top, bottom = min(y1, y2), max(y1, y2)

            fail = False
            for x in range(left, right + 1):
                for y in range(top, bottom + 1):
                    p = (x, y)
                    if p not in reds and p not in greens:
                        fail = True
                        break
            if not fail:
                surface = (right - left + 1) * (bottom - top + 1)
                if surface > max_surface:
                    print(f"new max surface {surface}")
                    max_surface = surface


    # Flood fill outside space starting from the width, height
    # q = set([(width, height)])
    # whites = set()
    # while len(q) != 0:
    #     p = q.pop()
    #     if p not in reds and p not in greens:
    #         whites.add(p)

    #         if p[0] > 0:
    #             np = (p[0]-1, p[1])
    #             if np not in whites and np not in q and np not in reds and np not in greens:
    #                 q.add(np)
    #         if p[0] < width:
    #             np = (p[0]+1, p[1])
    #             if np not in whites and np not in q and np not in reds and np not in greens:
    #                 q.add(np)
            
    #         if p[1] > 0:
    #             np = (p[0], p[1]-1)
    #             if np not in whites and np not in q and np not in reds and np not in greens:
    #                 q.add(np)
    #         if p[1] < height:
    #             np = (p[0], p[1]+1)
    #             if np not in whites and np not in q and np not in reds and np not in greens:
    #                 q.add(np)
    
    # for y in range (height+1):
    #     print(''.join([tile_char(reds, whites, x, y) for x in range (width+1)]))

    return max_surface

points = []
width, height = 0, 0
min_x, min_y = float('inf'), float('inf')
# Collect all points from the input
with open('input/9.txt', 'r') as input:
    for l in input.readlines():
        nx, ny = [int(x) for x in l.split(',')]
        points.append((nx, ny))
        if nx >= width:
            width = nx + 1
        if nx < min_x:
            min_x = nx
        if ny >= height:
            height = ny + 1
        if ny < min_y:
            min_y = ny

print(f"{min_x},{min_y} to {width},{height}")

print(part2(points, width, height))