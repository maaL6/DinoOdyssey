#include "Game_Utils.h"

#include <SDL2/SDL.h>
#include <cstdio>
#include <exception>

static bool FileExists(const std::string& path) {
    FILE* file = fopen(path.c_str(), "rb");
    if (file) fclose(file);
    return file != nullptr;
}

static std::string FindGameFolder() {
    std::string executableFolder;
    if (char* base = SDL_GetBasePath()) {
        executableFolder = base;
        SDL_free(base);
    }
    for (const std::string& start : {std::string(), executableFolder}) {
        std::string folder = start;
        for (int level = 0; level < 4; ++level) {
            if (FileExists(folder + "font/pixel_font.ttf")) return folder;
            folder += "../";
        }
    }
    return "";
}

std::string GamePath(const std::string& relativePath) {
    static const std::string folder = FindGameFolder();
    return folder + relativePath;
}

int GetHighScoreFromFile(const std::string& path) {
    FILE* file = fopen(path.c_str(), "r");
    int highscore = 0;

    if (file) {
        char buffer[16] = {0};
        if (fgets(buffer, sizeof(buffer), file) != nullptr) {
            try {
                highscore = std::stoi(std::string(buffer));
            } catch (const std::exception&) {
                highscore = 0;
            }
        }
        fclose(file);
    }
    return highscore;
}

void UpdateHighScore(const std::string& path, int score, int old_high_score) {
    if (score > old_high_score) {
        FILE* file = fopen(path.c_str(), "w");
        if (file) {
            fprintf(file, "%d", score);
            fclose(file);
        }
    }
}
