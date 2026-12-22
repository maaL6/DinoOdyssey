#ifndef GAME_UTILS_H_
#define GAME_UTILS_H_

#include <string>

// Full path of a file in the game folder (images/, sound/, font/ and the saved numbers).
// The folder is searched for around the working directory and the executable, so the
// game starts from an IDE, a terminal or a double click alike.
std::string GamePath(const std::string& relativePath);

// Saved progress: one file per number. A missing or damaged file counts as 0.
int LoadNumber(const std::string& path);
void SaveNumber(const std::string& path, int number);

#endif
