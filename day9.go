package main

import (
	"bufio"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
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
					fmt.Printf("fill %d.%d%% done, queue is %d long (%d MiB)\n", promille/10, promille%10, len(q), len(q)*16/1024/1024)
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

	floor := NewBitmap(max.x+2, max.y+2, Point{min.x - 1, min.y - 1})

	for i, p := range points {
		floor.Set(p.x, p.y, TileRed)

		prevPoint := points[len(points)-1]
		if i > 0 {
			prevPoint = points[i-1]
		}

		for x := Min(p.x, prevPoint.x); x <= Max(p.x, prevPoint.x); x++ {
			for y := Min(p.y, prevPoint.y); y <= Max(p.y, prevPoint.y); y++ {
				if floor.Get(x, y) == TileUnknown {
					floor.Set(x, y, TileRed)
				}
			}
		}
	}

	fmt.Printf("%d total pixels\n", len(floor.bitmap)*len(floor.bitmap[0]))
	floor.Floodfill(min.x-1, min.y-1, TileWhite)

	// for x := min.x; x <= max.x; x++ {
	// 	paint := false
	// 	for y := min.y; y <= max.y; y++ {
	// 		if paint && floor.Get(x, y) == TileUnknown {
	// 			floor.Set(x, y, TileGreen)
	// 		}
	// 		if !paint && floor.Get(x, y) == TileRed {
	// 			paint = true
	// 		} else if paint && floor.Get(x, y) == TileRed {
	// 			paint = false
	// 		}
	// 	}
	// 	if x%10000 == 0 {
	// 		fmt.Printf("green paiting %0.1f%%\n", 100*float64(x-min.x)/float64(max.x-min.x))
	// 	}
	// }
	// fmt.Printf("green painting done\n")

	max_surface := atomic.Uint64{}

	checkTile := func(i int, p1 Point, wg *sync.WaitGroup) {
		dec := 0
		for j, p2 := range points {
			ndec := 20 * j / len(points)
			if ndec > dec {
				dec = ndec
				//fmt.Printf("%d: %d%% done\n", i, dec*5)
			}
			l := Max(p1.x, p2.x) - Min(p1.x, p2.x) + 1
			h := Max(p1.y, p2.y) - Min(p1.y, p2.y) + 1
			surface := l * h

			if surface < max_surface.Load() {
				continue // No point in validating this rectangle as it can never outperform our current best result
			}

			all_good := true
			for y := Min(p1.y, p2.y); y <= Max(p1.y, p2.y); y++ {
				for x := Min(p1.x, p2.x); x <= Max(p1.x, p2.x); x++ {
					if floor.Get(x, y) == TileUnknown {
						all_good = false
						break
					}
				}
				if !all_good {
					break
				}
			}

			if all_good {
				for {
					mx := max_surface.Load()
					if surface > mx {
						if max_surface.CompareAndSwap(mx, surface) {
							fmt.Printf("%d: new max surface %d\n", i, surface)
							break
						}
					} else {
						break
					}
				}
			}
		}
		fmt.Printf("%d: point finished\n", i)
		wg.Done()
	}

	wg := &sync.WaitGroup{}
	wg.Add(len(points))
	for i, p1 := range points {
		go checkTile(i, p1, wg)
	}

	wg.Wait()
	fmt.Println(max_surface.Load())

	// for y := uint64(0); y <= max.y+2; y++ {
	// 	for x := uint64(0); x <= max.x+2; x++ {
	// 		t := floor.Get(x, y)
	// 		switch t {
	// 		case TileGreen:
	// 			fmt.Print("X")
	// 		case TileOutOfRange:
	// 			fmt.Print("-")
	// 		case TileRed:
	// 			fmt.Print("#")
	// 		case TileUnknown:
	// 			fmt.Print("?")
	// 		case TileWhite:
	// 			fmt.Print(".")
	// 		default:
	// 			fmt.Print("!")
	// 		}
	// 	}
	// 	fmt.Println()
	// }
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
