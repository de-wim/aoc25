run-%: %.py
	python $<

run-%: %.exe
	./$<

%.exe: %.cpp
	g++ $< -o $@

%.exe: %.adb
	gnatmake -o $@ $<

run-example-day%: aoc25-rs/src/bin/day%.rs
	cd aoc25-rs; cargo run --bin day$* ../examples/$*.txt

run-day%: aoc25-rs/src/bin/day%.rs
	cd aoc25-rs; cargo run --bin day$* ../input/$*.txt

run-day%: day*.go
	CGO_ENABLED=0 go run $<