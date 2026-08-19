CC = g++
CFLAGS = -Wall -Wextra -pedantic -std=c++20 -g
C_FILES = $(wildcard src/*.cpp)
OBJS = $(C_FILES:.cpp=.o)

ifeq ($(OS),Windows_NT)
	PAGIN = more
else
	PAGIN = less
endif

all: test

lib: $(OBJS)
	ar rcs bin/libalgebra.a $(OBJS)

%.o: %.cpp
	$(CC) $(CFLAGS) -c $< -o $@

test: lib
	$(CC) $(CFLAGS) -c test/test.cpp -o test/test.o
	$(CC) -Lbin -lalgebra test/test.o -o bin/test.exe

clean:
	rm -rf bin/* *.o

license:
	$(PAGIN) LICENSE

.PHONY: clean license
