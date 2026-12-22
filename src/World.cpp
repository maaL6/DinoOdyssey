#include "World.h"

#include <algorithm>
#include <cmath>

namespace {

const float SPAWN_AHEAD = 400;  // how far past the right edge the ground is prepared

const float FIRST_PLATFORM_LENGTH = 1500;

// Distances below are in ticks, i.e. multiplied by the current speed, so that a jump
// covers the same share of a gap however fast the game runs.
// A jump lasts 56 ticks on flat ground, 47 when landing one level up, 62 one level down.
const int GAP_UP_MIN = 32, GAP_UP_MAX = 40;
const int GAP_DOWN_MIN = 38, GAP_DOWN_MAX = 52;
const int PLATFORM_MIN = 360, PLATFORM_MAX = 600;
const int CLEAR_AFTER_LANDING = 60;
const int CLEAR_BEFORE_EDGE = 80;
const int SPACING_EASY = 95, SPACING_HARD = 72, SPACING_SPREAD = 50;
const int HIGH_ROBOT_TO_POISON = 36;
const int SPACING_WITH_KEY = 96;  // room to jump for a key, land, and jump again

const float POWERUP_PROBABILITY = 0.5f;
const float KEY_PROBABILITY = 0.4f;

const float POISON_SIZE = 45, POISON_HEIGHT = 35, POISON_STEP = 50;
const float ROBOT_SIZE = 50, ROBOT_PAIR_STEP = 60;
const float POWERUP_SIZE = 50, POWERUP_HEIGHT = 36;
const float KEY_SIZE = 50, KEY_HEIGHT = 200;  // level with the top of a jump, so it cannot be overshot
const float BULLET_SIZE = 50;

const double MAX_FRAME_SECONDS = 0.25;

template <typename T, typename Predicate>
void EraseIf(std::vector<T>& items, Predicate predicate) {
    items.erase(std::remove_if(items.begin(), items.end(), predicate), items.end());
}

}  // namespace

bool Overlaps(const Box& a, const Box& b) {
    return a.x <= b.Right() && b.x <= a.Right() && a.y <= b.Bottom() && b.y <= a.Bottom();
}

void World::Reset(unsigned seed) {
    rng.seed(seed);

    platforms = {{0, GROUND_LEVEL_LOW, FIRST_PLATFORM_LENGTH}};
    obstacles.clear();
    powerUps.clear();
    keys.clear();
    bullets.clear();

    player = {158, GROUND_LEVEL_LOW - 50, 35, 50};
    previousPlayerY = player.y;
    velocityY = 0;
    onGround = true;
    dead = false;
    hearts = MAX_HEARTS;
    ammo = 0;
    invincibleTicks = 0;

    speed = START_SPEED;
    distance = 0;
    points = 0;

    ticks = 0;
    ticksSinceGround = 0;
    jumpBuffer = 0;
    shootPressed = false;
}

void World::PressJump() { jumpBuffer = JUMP_BUFFER_TICKS; }

void World::PressShoot() { shootPressed = true; }

unsigned World::Tick() {
    unsigned events = 0;
    if (dead) return events;

    ++ticks;
    points += speed / START_SPEED / TICKS_PER_POINT;
    if (invincibleTicks > 0) --invincibleTicks;

    Scroll();
    MovePlayer(events);

    if (shootPressed && ammo > 0) {
        --ammo;
        bullets.push_back({{player.x - 11, player.y - 8, BULLET_SIZE, BULLET_SIZE}, 0});
        events |= EVENT_SHOOT;
    }
    shootPressed = false;

    HitRobots();
    HitObstacles(events);
    CollectPowerUps(events);
    CollectKeys(events);

    if (player.y > WORLD_HEIGHT) hearts = 0;
    if (hearts <= 0) {
        dead = true;
        events |= EVENT_DEATH;
    }

    // Tests and long sessions may set the speed directly, so only ever raise it.
    float ramp = START_SPEED + (MAX_SPEED - START_SPEED) * ticks / TICKS_TO_MAX_SPEED;
    speed = std::max(speed, std::min(ramp, MAX_SPEED));
    return events;
}

void World::Scroll() {
    distance += speed;
    for (Platform& platform : platforms) platform.x -= speed;
    for (Obstacle& obstacle : obstacles) obstacle.box.x -= speed;
    for (Box& powerUp : powerUps) powerUp.x -= speed;
    for (Box& key : keys) key.x -= speed;
    for (Bullet& bullet : bullets) {
        bullet.box.x += BULLET_SPEED;
        bullet.travelled += BULLET_SPEED;
    }

    EraseIf(platforms, [](const Platform& p) { return p.Right() < 0; });
    EraseIf(obstacles, [](const Obstacle& o) { return o.box.Right() < 0; });
    EraseIf(powerUps, [](const Box& p) { return p.Right() < 0; });
    EraseIf(keys, [](const Box& k) { return k.Right() < 0; });
    EraseIf(bullets, [](const Bullet& b) { return b.travelled > BULLET_RANGE; });

    while (platforms.back().Right() < WORLD_WIDTH + SPAWN_AHEAD) SpawnPlatform();
}

void World::MovePlayer(unsigned& events) {
    if (jumpBuffer > 0) {
        --jumpBuffer;
        bool jumping = velocityY < 0;
        if (!jumping && ticksSinceGround <= COYOTE_TICKS) {
            velocityY = JUMP_VELOCITY;
            ticksSinceGround = COYOTE_TICKS + 1;
            jumpBuffer = 0;
            events |= EVENT_JUMP;
        }
    }

    previousPlayerY = player.y;
    player.y += velocityY + GRAVITY / 2;
    velocityY += GRAVITY;
    LandOnPlatforms();
}

void World::LandOnPlatforms() {
    onGround = false;
    if (velocityY >= 0) {
        for (const Platform& platform : platforms) {
            if (Overlaps(player, {platform.x, platform.y, platform.w, PLATFORM_THICKNESS})) {
                player.y = platform.y - player.h;
                velocityY = 0;
                onGround = true;
            }
        }
    }
    if (onGround) ticksSinceGround = 0;
    else ++ticksSinceGround;
}

void World::HitRobots() {
    EraseIf(bullets, [this](const Bullet& bullet) {
        auto hit = std::find_if(obstacles.begin(), obstacles.end(), [&](const Obstacle& obstacle) {
            return obstacle.type == ObstacleType::Robot && Overlaps(bullet.box, obstacle.box);
        });
        if (hit == obstacles.end()) return false;
        obstacles.erase(hit);
        points += ROBOT_POINTS;
        return true;
    });
}

void World::HitObstacles(unsigned& events) {
    if (invincibleTicks > 0) return;
    auto hit = std::find_if(obstacles.begin(), obstacles.end(),
                            [this](const Obstacle& obstacle) { return Overlaps(player, obstacle.box); });
    if (hit == obstacles.end()) return;
    obstacles.erase(hit);
    --hearts;
    invincibleTicks = INVINCIBLE_TICKS;
    events |= EVENT_HURT;
}

void World::CollectPowerUps(unsigned& events) {
    EraseIf(powerUps, [&](const Box& powerUp) {
        if (!Overlaps(player, powerUp)) return false;
        ammo = std::min(ammo + AMMO_PER_POWERUP, MAX_AMMO);
        events |= EVENT_PICKUP;
        return true;
    });
}

void World::CollectKeys(unsigned& events) {
    EraseIf(keys, [&](const Box& key) {
        if (!Overlaps(player, key)) return false;
        points += KEY_POINTS;
        events |= EVENT_KEY;
        return true;
    });
}

void World::SpawnPlatform() {
    const Platform last = platforms.back();
    bool goingUp = last.y == GROUND_LEVEL_LOW;
    int gap = goingUp ? RandomInt(GAP_UP_MIN, GAP_UP_MAX) : RandomInt(GAP_DOWN_MIN, GAP_DOWN_MAX);

    Platform platform;
    platform.x = last.Right() + gap * speed;
    platform.y = goingUp ? GROUND_LEVEL_HIGH : GROUND_LEVEL_LOW;
    platform.w = std::min(RandomInt(PLATFORM_MIN, PLATFORM_MAX) * speed, MAX_PLATFORM_LENGTH);
    platforms.push_back(platform);
    FillPlatform(platform);
}

void World::FillPlatform(const Platform& platform) {
    int minSpacing = static_cast<int>(SPACING_EASY + (SPACING_HARD - SPACING_EASY) * Difficulty());
    float end = platform.Right() - CLEAR_BEFORE_EDGE * speed;
    float x = platform.x + CLEAR_AFTER_LANDING * speed;
    std::vector<float> freeSpots, keySpots;

    while (x < end) {
        x = PlacePattern(x, platform.y);
        int spacing = RandomInt(minSpacing, minSpacing + SPACING_SPREAD);
        float middle = x + spacing * speed / 2;
        x += spacing * speed;
        freeSpots.push_back(middle - POWERUP_SIZE / 2);
        // Never after the last obstacle: the jump for the key could end in the gap.
        if (spacing >= SPACING_WITH_KEY && x < end) keySpots.push_back(middle - KEY_SIZE / 2);
    }

    if (Chance(POWERUP_PROBABILITY)) {
        float spot = freeSpots[RandomInt(0, static_cast<int>(freeSpots.size()) - 1)];
        spot = std::min(spot, platform.Right() - POWERUP_SIZE);
        powerUps.push_back({spot, platform.y - POWERUP_HEIGHT, POWERUP_SIZE, POWERUP_SIZE});
    }

    if (!keySpots.empty() && Chance(KEY_PROBABILITY)) {
        float spot = keySpots[RandomInt(0, static_cast<int>(keySpots.size()) - 1)];
        keys.push_back({spot, platform.y - KEY_HEIGHT, KEY_SIZE, KEY_SIZE});
    }
}

// Adds one obstacle, or a small group cleared with a single jump. Returns its right edge.
// Harder groups join the mix as the game speeds up.
float World::PlacePattern(float x, float ground) {
    auto poison = [&](float left) {
        obstacles.push_back({ObstacleType::Poison, {left, ground - POISON_HEIGHT, POISON_SIZE, POISON_SIZE}});
        return left + POISON_SIZE;
    };
    auto robot = [&](float left, int altitude) {
        obstacles.push_back({ObstacleType::Robot, {left, ground - ROBOT_SIZE - altitude, ROBOT_SIZE, ROBOT_SIZE}});
        return left + ROBOT_SIZE;
    };
    // Low robots must be jumped or shot; high ones pass overhead if the player stays down.
    auto lowRobot = [&](float left) { return robot(left, RandomInt(0, 30)); };
    auto highRobot = [&](float left) { return robot(left, RandomInt(60, 99)); };

    const float unlockedAt[] = {0, 0, 0, 0.1f, 0.25f, 0.4f, 0.6f};
    int unlocked = 0;
    for (float difficulty : unlockedAt) if (Difficulty() >= difficulty) ++unlocked;

    switch (RandomInt(0, unlocked - 1)) {
    case 0: return poison(x);
    case 1: return lowRobot(x);
    case 2: return highRobot(x);
    case 3: poison(x); return poison(x + POISON_STEP);
    case 4: return poison(highRobot(x) + HIGH_ROBOT_TO_POISON * speed);
    case 5: lowRobot(x); return lowRobot(x + ROBOT_PAIR_STEP);
    default: poison(x); poison(x + POISON_STEP); return poison(x + 2 * POISON_STEP);
    }
}

int World::RandomInt(int low, int high) { return std::uniform_int_distribution<int>(low, high)(rng); }

bool World::Chance(float probability) { return std::bernoulli_distribution(probability)(rng); }

int FixedStep::Advance(double seconds) {
    pending += std::min(seconds, MAX_FRAME_SECONDS);
    int steps = static_cast<int>(pending * TICKS_PER_SECOND);
    pending -= static_cast<double>(steps) / TICKS_PER_SECOND;
    return steps;
}
