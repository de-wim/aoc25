run-%: %.py
	python $<

run-%: %.exe
	./$<

%.exe: %.cpp
	g++ $< -o $@

%.exe: %.adb
	gnatmake -o $@ $<