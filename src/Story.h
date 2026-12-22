#ifndef STORY_H_
#define STORY_H_

#include <string>
#include <vector>

// One piece of Dino's past. Each key found in the game recovers the next one.
struct Memory {
    std::string title;
    std::vector<std::string> lines;  // at most MAX_MEMORY_LINES, about 45 characters each
};

const int MAX_MEMORY_LINES = 7;

extern const std::vector<Memory> STORY;

#endif
