#ifndef GAME_UTILS_H_
#define GAME_UTILS_H_

#include <string>

// Full path of a file in the game folder (images/, sound/, font/, high_score.txt).
// The folder is searched for around the working directory and the executable, so the
// game starts from an IDE, a terminal or a double click alike.
std::string GamePath(const std::string& relativePath);

int GetHighScoreFromFile(const std::string& path);
void UpdateHighScore(const std::string& path, int score, int old_high_score);

#endif
