package main

import (
	"bufio"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
)

type Point struct {
	x, y uint64
}

func ParsePoint(line string) (Point, error) {
	nums := []uint64{}
	for _, word := range strings.Split(string(line), ",") {
		num, err := strconv.ParseUint(strings.TrimSpace(word), 10, 64)
		if err != nil {
			return Point{}, err
		}
		nums = append(nums, num)
	}

	if len(nums) != 2 {
		return Point{}, fmt.Errorf("invalid point format: %s", line)
	}

	return Point{
		x: nums[0],
		y: nums[1],
	}, nil
}

type Tile byte

const (
	TileUnknown Tile = iota
	TileWhite
	TileRed
	TileGreen
	TileOutOfRange
)

type Bitmap struct {
	offset Point
	bitmap [][]Tile
}

func NewBitmap(width, height uint64, offset Point) *Bitmap {
	width = width - offset.x
	height = height - offset.y
	bitmap := make([][]Tile, width)
	for x := uint64(0); x < width; x++ {
		bitmap[x] = make([]Tile, height)
	}

	return &Bitmap{
		offset: offset,
		bitmap: bitmap,
	}
}

func (b *Bitmap) Get(x, y uint64) Tile {
	x, y = x-b.offset.x, y-b.offset.y
	if x >= uint64(len(b.bitmap)) || y >= uint64(len(b.bitmap[0])) {
		return TileOutOfRange
	}
	return b.bitmap[x][y]
}

func (b *Bitmap) Set(x, y uint64, t Tile) {
	x, y = x-b.offset.x, y-b.offset.y
	if x >= uint64(len(b.bitmap)) || y >= uint64(len(b.bitmap[0])) {
		return
	}
	b.bitmap[x][y] = t
}

func (b *Bitmap) Floodfill(x, y uint64, t Tile) {
	origTile := b.Get(x, y)
	b.Set(x, y, t)

	count := 0
	totalCount := len(b.bitmap) * len(b.bitmap[0])
	promille := 0

	fmt.Printf("filling %v tiles at %d, %d with %v\n", origTile, x, y, t)
	q := []Point{{x, y}}
	for len(q) > 0 {
		p := q[0]
		q = q[1:]

		for _, np := range []Point{
			{p.x, p.y + 1},
			{p.x, p.y - 1},
			{p.x + 1, p.y},
			{p.x, p.y + 1},
		} {
			if b.Get(np.x, np.y) == origTile {
				q = append(q, np)
				b.Set(np.x, np.y, t)
				count++
				nPromille := 1000 * count / totalCount
				if promille != nPromille {
					promille = nPromille
					fmt.Printf("fill %d.%d%% done\n", promille/10, promille%10)
				}
			}
		}
	}
	fmt.Printf("done! %d tiles colored\n", count)
}

func main() {
	f, err := os.Open("input/9.txt")
	if err != nil {
		panic(err)
	}
	defer f.Close()

	points := make([]Point, 0, 10000)
	reader := bufio.NewReader(f)

	max := Point{}
	min := Point{x: math.MaxUint64, y: math.MaxUint64}

	for {
		line, _, err := reader.ReadLine()
		if err != nil {
			break
		}
		p, err := ParsePoint(string(line))
		if err != nil {
			panic(err)
		}

		if p.x < min.x {
			min.x = p.x
		}

		if p.x > max.x {
			max.x = p.x
		}

		if p.y < min.y {
			min.y = p.y
		}

		if p.y > max.y {
			max.y = p.y
		}

		points = append(points, p)
	}

	fmt.Printf("%d points\n", len(points))
	fmt.Printf("min = %v\n", min)
	fmt.Printf("max = %v\n", max)

	floor := NewBitmap(max.x-min.x+1, max.y-min.y+1, min)

	for i, p := range points {
		floor.Set(p.x, p.y, TileRed)

		prevPoint := points[len(points)-1]
		if i > 0 {
			prevPoint = points[i-1]
		}

		for x := Min(p.x, prevPoint.x); x <= Max(p.x, prevPoint.x); x++ {
			for y := Min(p.y, prevPoint.y); y <= Max(p.y, prevPoint.y); y++ {
				if floor.Get(x, y) == TileUnknown {
					floor.Set(x, y, TileGreen)
				}
			}
		}
	}

	fmt.Printf("%d total pixels\n", len(floor.bitmap)*len(floor.bitmap[0]))
	floor.Floodfill(min.x-1, min.y-1, TileWhite)
}

func Min(a, b uint64) uint64 {
	if a < b {
		return a
	}
	return b
}

func Max(a, b uint64) uint64 {
	if a > b {
		return a
	}
	return b
}
