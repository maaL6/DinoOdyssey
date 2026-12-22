#ifndef WORLD_H_
#define WORLD_H_

#include <random>
#include <vector>

// All game rules live here, with no SDL dependency, so they can be unit tested.
// Time is counted in ticks: the world always advances TICKS_PER_SECOND times per second.

const int TICKS_PER_SECOND = 60;

const float WORLD_WIDTH = 800;
const float WORLD_HEIGHT = 500;
const float GROUND_LEVEL_HIGH = 300;
const float GROUND_LEVEL_LOW = 400;
const float PLATFORM_THICKNESS = 5;
const float MAX_PLATFORM_LENGTH = 3200;

const float JUMP_VELOCITY = -14.0f;
const float GRAVITY = 0.5f;
const int COYOTE_TICKS = 6;       // a jump still counts this long after leaving an edge
const int JUMP_BUFFER_TICKS = 6;  // a jump pressed this long before landing still counts

const float START_SPEED = 5.0f;
const float MAX_SPEED = 9.0f;
const int TICKS_TO_MAX_SPEED = 120 * TICKS_PER_SECOND;

const int MAX_HEARTS = 3;
const int INVINCIBLE_TICKS = 90;

const int MAX_AMMO = 10;
const int AMMO_PER_POWERUP = 3;
const float BULLET_SPEED = 5.0f;
const float BULLET_RANGE = 200;

const int TICKS_PER_POINT = 7;    // at START_SPEED; faster running scores faster
const int ROBOT_POINTS = 50;
const int KEY_POINTS = 100;

struct Box {
    float x, y, w, h;
    float Right() const { return x + w; }
    float Bottom() const { return y + h; }
};

bool Overlaps(const Box& a, const Box& b);

struct Platform {
    float x, y, w;
    float Right() const { return x + w; }
};

enum class ObstacleType { Poison, Robot };

struct Obstacle {
    ObstacleType type;
    Box box;
};

struct Bullet {
    Box box;
    float travelled;
};

// Bit flags returned by World::Tick so the caller can play sounds.
enum WorldEvent : unsigned {
    EVENT_JUMP = 1,
    EVENT_SHOOT = 2,
    EVENT_PICKUP = 4,
    EVENT_HURT = 8,
    EVENT_DEATH = 16,
    EVENT_KEY = 32,
};

class World {
public:
    explicit World(unsigned seed) { Reset(seed); }

    void Reset(unsigned seed);
    void PressJump();
    void PressShoot();
    unsigned Tick();

    int Score() const { return static_cast<int>(points); }

    // 0 at START_SPEED, 1 at MAX_SPEED.
    float Difficulty() const { return (speed - START_SPEED) / (MAX_SPEED - START_SPEED); }

    std::vector<Platform> platforms;
    std::vector<Obstacle> obstacles;
    std::vector<Box> powerUps;
    std::vector<Box> keys;  // story keys, only reachable with a jump
    std::vector<Bullet> bullets;

    Box player;
    float previousPlayerY;  // for render interpolation
    float velocityY;
    bool onGround;
    bool dead;
    int hearts;
    int ammo;
    int invincibleTicks;

    float speed;      // pixels per tick, shared by everything on the ground
    double distance;  // total pixels scrolled
    double points;

private:
    void Scroll();
    void MovePlayer(unsigned& events);
    void LandOnPlatforms();
    void HitRobots();
    void HitObstacles(unsigned& events);
    void CollectPowerUps(unsigned& events);
    void CollectKeys(unsigned& events);
    void SpawnPlatform();
    void FillPlatform(const Platform& platform);
    float PlacePattern(float x, float ground);
    int RandomInt(int low, int high);
    bool Chance(float probability);

    std::mt19937 rng;
    int ticks;
    int ticksSinceGround;
    int jumpBuffer;
    bool shootPressed;
};

// Turns variable frame times into a whole number of world ticks.
class FixedStep {
public:
    int Advance(double seconds);
    float Alpha() const { return static_cast<float>(pending * TICKS_PER_SECOND); }

private:
    double pending = 0;
};

#endif
