#include "Game_Utils.h"

#include <SDL2/SDL.h>
#include <cstdio>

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

int LoadNumber(const std::string& path) {
    FILE* file = fopen(path.c_str(), "r");
    int number = 0;
    if (file) {
        if (fscanf(file, "%d", &number) != 1) number = 0;
        fclose(file);
    }
    return number;
}

void SaveNumber(const std::string& path, int number) {
    FILE* file = fopen(path.c_str(), "w");
    if (file) {
        fprintf(file, "%d", number);
        fclose(file);
    }
}
