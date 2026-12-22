// Unit tests for the game rules. No SDL and no test framework needed.
#include "../src/World.h"

#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>

static int failures = 0;

#define CHECK(condition, ...)                                      \
    do {                                                           \
        if (!(condition)) {                                        \
            ++failures;                                            \
            std::printf("  FAILED %s:%d %s: ", __FILE__, __LINE__, #condition); \
            std::printf(__VA_ARGS__);                              \
            std::printf("\n");                                     \
        }                                                          \
    } while (0)

static const int MINUTE = 60 * TICKS_PER_SECOND;

// One endless empty platform, so a test controls everything on it.
static World FlatWorld() {
    World world(1);
    world.platforms = {{0, GROUND_LEVEL_LOW, 1e6f}};
    world.obstacles.clear();
    world.powerUps.clear();
    world.keys.clear();
    world.Tick();
    return world;
}

static Obstacle PoisonAt(float x) { return {ObstacleType::Poison, {x, GROUND_LEVEL_LOW - 35, 45, 45}}; }
static Obstacle RobotAt(float x) { return {ObstacleType::Robot, {x, GROUND_LEVEL_LOW - 50, 50, 50}}; }

// Runs without dying so long sessions can be inspected.
static void KeepAlive(World& world) {
    world.hearts = MAX_HEARTS;
    world.dead = false;
    if (world.player.Bottom() > GROUND_LEVEL_LOW) {
        world.player.y = GROUND_LEVEL_LOW - world.player.h;
        world.velocityY = 0;
    }
}

static void OnlySpawnsWhatIsAboutToBeSeen() {
    World world(1);
    size_t platforms = 0, obstacles = 0;
    for (int i = 0; i < 5 * MINUTE; ++i) {
        world.Tick();
        KeepAlive(world);
        platforms = std::max(platforms, world.platforms.size());
        obstacles = std::max(obstacles, world.obstacles.size());
    }
    CHECK(platforms <= 5, "%zu platforms alive", platforms);
    CHECK(obstacles <= 40, "%zu obstacles alive", obstacles);
}

static void SpeedChangesApplyToGroundAlreadySpawned() {
    World world = FlatWorld();
    world.obstacles = {PoisonAt(700)};
    world.speed = 8;
    float ground = world.platforms[0].x, poison = world.obstacles[0].box.x;
    world.Tick();
    CHECK(std::fabs(ground - world.platforms[0].x - 8) < 0.1f, "ground moved %.2f", ground - world.platforms[0].x);
    CHECK(std::fabs(poison - world.obstacles[0].box.x - 8) < 0.1f, "poison moved %.2f", poison - world.obstacles[0].box.x);
}

static void SpeedRisesToTheCap() {
    World world(1);
    for (int i = 0; i < MINUTE; ++i) { world.Tick(); KeepAlive(world); }
    CHECK(world.speed > START_SPEED + 1, "speed %.2f after 1 minute", world.speed);
    for (int i = 0; i < 4 * MINUTE; ++i) { world.Tick(); KeepAlive(world); }
    CHECK(world.speed == MAX_SPEED, "speed %.2f after 5 minutes", world.speed);
}

static World WorldFallingOffAnEdge(int ticksAfterEdge) {
    World world = FlatWorld();
    world.platforms = {{0, GROUND_LEVEL_LOW, world.player.x + 1}, {5000, GROUND_LEVEL_LOW, 1e6f}};
    while (world.onGround) world.Tick();
    for (int i = 1; i < ticksAfterEdge; ++i) world.Tick();
    return world;
}

static void CannotJumpInMidAir() {
    World world = WorldFallingOffAnEdge(COYOTE_TICKS + 2);
    world.PressJump();
    world.Tick();
    CHECK(world.velocityY > 0, "velocity %.2f", world.velocityY);
}

static void CannotJumpTwice() {
    World world = FlatWorld();
    world.PressJump();
    world.Tick();
    world.PressJump();
    for (int i = 0; i < 3; ++i) world.Tick();
    CHECK(world.velocityY > JUMP_VELOCITY + 1.5f, "velocity %.2f", world.velocityY);
}

static void CanStillJumpJustAfterAnEdge() {
    World world = WorldFallingOffAnEdge(COYOTE_TICKS - 2);
    world.PressJump();
    world.Tick();
    CHECK(world.velocityY < 0, "velocity %.2f", world.velocityY);
}

static void JumpPressedJustBeforeLandingCounts() {
    World world = FlatWorld();
    world.PressJump();
    world.Tick();
    while (world.velocityY < 0 || world.player.Bottom() < GROUND_LEVEL_LOW - 30) world.Tick();
    world.PressJump();
    for (int i = 0; i < JUMP_BUFFER_TICKS; ++i) world.Tick();
    CHECK(world.velocityY < 0, "velocity %.2f", world.velocityY);
}

static void FallingIntoAGapIsFatal() {
    World world = WorldFallingOffAnEdge(1);
    unsigned events = 0;
    for (int i = 0; i < 2 * TICKS_PER_SECOND; ++i) events |= world.Tick();
    CHECK(world.dead, "player at y=%.0f", world.player.y);
    CHECK(events & EVENT_DEATH, "events %u", events);
}

static void AHitCostsOneHeartThenProtects() {
    World world = FlatWorld();
    world.obstacles = {PoisonAt(world.player.x + 60), PoisonAt(world.player.x + 120)};
    for (int i = 0; i < 40; ++i) world.Tick();
    CHECK(world.hearts == MAX_HEARTS - 1, "%d hearts", world.hearts);
    CHECK(world.invincibleTicks > 0, "%d invincible ticks", world.invincibleTicks);
}

static void ThreeSeparateHitsAreFatal() {
    World world = FlatWorld();
    for (int hit = 1; hit <= MAX_HEARTS; ++hit) {
        CHECK(!world.dead, "dead before hit %d", hit);
        world.obstacles = {PoisonAt(world.player.x)};
        world.Tick();
        for (int i = 0; i <= INVINCIBLE_TICKS && !world.dead; ++i) world.Tick();
    }
    CHECK(world.dead && world.hearts == 0, "%d hearts", world.hearts);
}

static void BulletsDestroyRobotsOnly() {
    World world = FlatWorld();
    world.ammo = 2;
    world.obstacles = {PoisonAt(world.player.x + 150), RobotAt(world.player.x + 230)};
    int score = world.Score();
    world.PressShoot();
    for (int i = 0; i < 20; ++i) world.Tick();
    CHECK(world.obstacles.size() == 1 && world.obstacles[0].type == ObstacleType::Poison, "%zu obstacles left", world.obstacles.size());
    CHECK(world.ammo == 1, "%d ammo", world.ammo);
    CHECK(world.Score() >= score + ROBOT_POINTS, "score %d", world.Score());
}

static void CannotShootWithoutAmmo() {
    World world = FlatWorld();
    world.PressShoot();
    world.Tick();
    CHECK(world.bullets.empty() && world.ammo == 0, "%zu bullets", world.bullets.size());
}

static void PowerUpsAddAmmoUpToTheLimit() {
    World world = FlatWorld();
    for (int expected : {3, 6, 9, 10, 10}) {
        world.powerUps = {{world.player.x, world.player.y, 50, 50}};
        world.Tick();
        CHECK(world.ammo == expected, "%d ammo, expected %d", world.ammo, expected);
    }
}

static void ResetClearsBullets() {
    World world = FlatWorld();
    world.ammo = 1;
    world.PressShoot();
    world.Tick();
    CHECK(world.bullets.size() == 1, "%zu bullets", world.bullets.size());
    world.Reset(2);
    CHECK(world.bullets.empty(), "%zu bullets", world.bullets.size());
}

static void EveryActionReportsItsEvent() {
    World world = FlatWorld();
    world.PressJump();
    CHECK(world.Tick() == EVENT_JUMP, "no jump event");
    world = FlatWorld();
    world.ammo = 1;
    world.PressShoot();
    CHECK(world.Tick() == EVENT_SHOOT, "no shoot event");
    world = FlatWorld();
    world.powerUps = {world.player};
    CHECK(world.Tick() == EVENT_PICKUP, "no pickup event");
    world = FlatWorld();
    world.obstacles = {PoisonAt(world.player.x)};
    CHECK(world.Tick() == EVENT_HURT, "no hurt event");
    CHECK(world.Tick() == 0, "an event without any action");
}

static void BulletsStopAtTheirRange() {
    World world = FlatWorld();
    world.ammo = 1;
    world.PressShoot();
    world.Tick();
    float start = world.bullets[0].box.x, furthest = start;
    while (!world.bullets.empty()) {
        furthest = world.bullets[0].box.x;
        world.Tick();
    }
    CHECK(std::fabs(furthest - start - BULLET_RANGE) <= BULLET_SPEED, "flew %.0f px", furthest - start);
}

static void ScoreGrowsWithDistance() {
    World slow = FlatWorld(), fast = FlatWorld();
    fast.speed = 2 * START_SPEED;
    for (int i = 0; i < 700; ++i) { slow.Tick(); fast.Tick(); }
    CHECK(std::abs(slow.Score() - 700 / TICKS_PER_POINT) <= 5, "score %d after 700 ticks", slow.Score());
    CHECK(fast.Score() > slow.Score() * 1.8, "%d at double speed, %d at normal speed", fast.Score(), slow.Score());
}

static void PowerUpsAreSafeToCollect() {
    int seen = 0, blocked = 0, overGap = 0;
    for (unsigned seed = 1; seed <= 10; ++seed) {
        World world(seed);
        for (int i = 0; i < 3 * MINUTE; ++i) {
            world.Tick();
            KeepAlive(world);
            for (const Box& powerUp : world.powerUps) {
                ++seen;
                bool supported = false;
                for (const Platform& p : world.platforms) supported |= powerUp.x >= p.x && powerUp.Right() <= p.Right() + 0.1f;
                if (!supported && powerUp.x > 0) ++overGap;
                for (const Obstacle& o : world.obstacles) if (Overlaps(powerUp, o.box)) ++blocked;
            }
        }
    }
    CHECK(seen > 0 && blocked == 0 && overGap == 0, "%d seen, %d inside an obstacle, %d over a gap", seen, blocked, overGap);
}

static void KeysNeedAJump() {
    World world = FlatWorld();
    world.keys = {{world.player.x + 100, GROUND_LEVEL_LOW - 200, 50, 50}};
    World jumping = world;
    unsigned events = 0;
    for (int i = 0; i < 40; ++i) events |= world.Tick();
    CHECK(!(events & EVENT_KEY) && world.keys.size() == 1, "collected while running");

    int score = jumping.Score();
    jumping.PressJump();
    for (int i = 0; i < 40; ++i) events |= jumping.Tick();
    CHECK(events & EVENT_KEY, "not collected by jumping");
    CHECK(jumping.keys.empty(), "%zu keys left", jumping.keys.size());
    CHECK(jumping.Score() >= score + KEY_POINTS, "score %d", jumping.Score());
}

static void KeysStartAfreshOnReset() {
    World world = FlatWorld();
    world.keys = {{500, 200, 50, 50}};
    world.Reset(2);
    CHECK(world.keys.empty(), "%zu keys", world.keys.size());
}

struct Census { int robots = 0, poisons = 0, powerUps = 0, keys = 0; std::vector<int> arrivals; };

static Census CountSpawns(unsigned seed, int ticks) {
    Census census;
    World world(seed);
    for (int i = 0; i < ticks; ++i) {
        // Everything passes x=400 exactly once, whatever the current speed.
        float speed = world.speed;
        auto crosses = [&](const Box& box) { return box.x >= 400 && box.x - speed < 400; };
        for (const Obstacle& o : world.obstacles) {
            if (!crosses(o.box)) continue;
            ++(o.type == ObstacleType::Robot ? census.robots : census.poisons);
            census.arrivals.push_back(i);
        }
        for (const Box& p : world.powerUps) if (crosses(p)) ++census.powerUps;
        for (const Box& k : world.keys) if (crosses(k)) ++census.keys;
        world.Tick();
        KeepAlive(world);
        world.player.y = -1000;  // out of reach, so nothing is collected or hit
        world.velocityY = 0;
    }
    return census;
}

static void AmmoIsScarcerThanRobots() {
    int robots = 0, ammo = 0;
    for (unsigned seed = 1; seed <= 10; ++seed) {
        Census census = CountSpawns(seed, 3 * MINUTE);
        robots += census.robots;
        ammo += census.powerUps * AMMO_PER_POWERUP;
    }
    CHECK(ammo < robots && ammo * 3 > robots, "%d ammo for %d robots", ammo, robots);
}

static void KeysAreRareButRegular() {
    int keys = 0;
    for (unsigned seed = 1; seed <= 20; ++seed) keys += CountSpawns(seed, 3 * MINUTE).keys;
    double seconds = 20 * 180.0 / std::max(keys, 1);
    CHECK(seconds > 18 && seconds < 40, "one key every %.0f s", seconds);
}

static void ObstaclesComeOften() {
    Census census = CountSpawns(3, 3 * MINUTE);
    double seconds = 180.0 / census.arrivals.size();
    CHECK(seconds < 2.2, "one obstacle every %.1f s", seconds);
}

static void ObstacleRhythmIsNotMonotonous() {
    int repeats = 0, total = 0;
    for (unsigned seed = 1; seed <= 5; ++seed) {
        std::vector<int> arrivals = CountSpawns(seed, 3 * MINUTE).arrivals;
        for (size_t i = 2; i < arrivals.size(); ++i, ++total) {
            int previous = arrivals[i - 1] - arrivals[i - 2], current = arrivals[i] - arrivals[i - 1];
            if (std::abs(current - previous) <= 2) ++repeats;
        }
    }
    CHECK(repeats * 5 < total, "%d of %d gaps repeat the previous one", repeats, total);
}

static bool SafeFor(World& world, int ticks) {
    for (int i = 0; i < ticks; ++i) if (world.Tick() & (EVENT_HURT | EVENT_DEATH)) return false;
    return true;
}

static bool JumpIsSafe(World world) {
    world.PressJump();
    do {
        if (!SafeFor(world, 1)) return false;
    } while (!world.onGround);
    return SafeFor(world, 10);
}

// A player with perfect foresight who never shoots must never be forced to take a hit,
// and must always have a humanly possible window to press jump.
static void EveryLevelCanBeDodged() {
    const int LOOKAHEAD = 50;
    int hurt = 0, tightest = LOOKAHEAD;
    for (unsigned seed = 1; seed <= 40; ++seed) {
        World world(seed);
        for (int tick = 0; tick < 4 * MINUTE && !world.dead; ++tick) {
            World walking = world;
            if (world.onGround && !SafeFor(walking, LOOKAHEAD)) {
                std::vector<int> takeoffs;
                World probe = world;
                for (int wait = 0; wait < LOOKAHEAD; ++wait) {
                    if (JumpIsSafe(probe)) takeoffs.push_back(wait);
                    if (!SafeFor(probe, 1)) break;
                }
                tightest = std::min(tightest, static_cast<int>(takeoffs.size()));
                int wait = takeoffs.empty() ? 0 : takeoffs[takeoffs.size() / 2];
                for (int i = 0; i < wait; ++i) world.Tick();
                tick += wait;
                world.PressJump();
            }
            if (world.Tick() & (EVENT_HURT | EVENT_DEATH)) ++hurt;
        }
    }
    CHECK(hurt == 0, "%d unavoidable hits", hurt);
    CHECK(tightest >= 8, "tightest jump window is %d ticks", tightest);
}

// Whenever a key comes near a player running on the ground, some jump must take it safely.
static void EveryKeyCanBeTakenSafely() {
    int offered = 0, unreachable = 0;
    for (unsigned seed = 1; seed <= 60; ++seed) {
        World world(seed);
        for (int tick = 0; tick < 3 * MINUTE; ++tick) {
            // The previous obstacle has just gone by: from here, look for a takeoff.
            bool approaching = !world.keys.empty() && world.onGround && world.keys[0].x > world.player.Right() &&
                               world.keys[0].x - world.player.Right() < 30 * world.speed;
            if (approaching) {
                ++offered;
                bool reachable = false;
                World probe = world;
                for (int wait = 0; wait < 50 && !reachable; ++wait) {
                    World jump = probe;
                    jump.PressJump();
                    bool safe = true, taken = false;
                    do {
                        unsigned events = jump.Tick();
                        if (events & (EVENT_HURT | EVENT_DEATH)) safe = false;
                        if (events & EVENT_KEY) taken = true;
                    } while (safe && !jump.onGround);
                    reachable = safe && taken && SafeFor(jump, 10);
                    if (!SafeFor(probe, 1)) break;
                }
                if (!reachable) ++unreachable;
                world.keys.clear();
            }
            world.Tick();
            KeepAlive(world);
        }
    }
    CHECK(offered >= 200 && unreachable == 0, "%d of %d keys unreachable", unreachable, offered);
}

static void SameGameSpeedOnEveryDisplay() {
    for (int hertz : {30, 60, 75, 144, 240}) {
        FixedStep step;
        int ticks = 0;
        for (int frame = 0; frame < 10 * hertz; ++frame) ticks += step.Advance(1.0 / hertz);
        CHECK(std::abs(ticks - 10 * TICKS_PER_SECOND) <= 1, "%d ticks in 10 s at %d Hz", ticks, hertz);
    }
}

static void ALongHitchDoesNotFastForward() {
    FixedStep step;
    int ticks = step.Advance(5.0);
    CHECK(ticks <= 15, "%d ticks after a 5 s hitch", ticks);
}

// Pass part of a test name to run only the matching tests.
int main(int argc, char** argv) {
    std::setvbuf(stdout, nullptr, _IONBF, 0);
#define RUN(test) do { if (argc > 1 && !std::strstr(#test, argv[1])) break; int before = failures; test(); std::printf("%s %s\n", failures == before ? "ok  " : "FAIL", #test); } while (0)
    RUN(OnlySpawnsWhatIsAboutToBeSeen);
    RUN(SpeedChangesApplyToGroundAlreadySpawned);
    RUN(SpeedRisesToTheCap);
    RUN(CannotJumpInMidAir);
    RUN(CannotJumpTwice);
    RUN(CanStillJumpJustAfterAnEdge);
    RUN(JumpPressedJustBeforeLandingCounts);
    RUN(FallingIntoAGapIsFatal);
    RUN(AHitCostsOneHeartThenProtects);
    RUN(ThreeSeparateHitsAreFatal);
    RUN(BulletsDestroyRobotsOnly);
    RUN(CannotShootWithoutAmmo);
    RUN(PowerUpsAddAmmoUpToTheLimit);
    RUN(ResetClearsBullets);
    RUN(EveryActionReportsItsEvent);
    RUN(BulletsStopAtTheirRange);
    RUN(ScoreGrowsWithDistance);
    RUN(PowerUpsAreSafeToCollect);
    RUN(KeysNeedAJump);
    RUN(KeysStartAfreshOnReset);
    RUN(KeysAreRareButRegular);
    RUN(AmmoIsScarcerThanRobots);
    RUN(ObstaclesComeOften);
    RUN(ObstacleRhythmIsNotMonotonous);
    RUN(EveryLevelCanBeDodged);
    RUN(EveryKeyCanBeTakenSafely);
    RUN(SameGameSpeedOnEveryDisplay);
    RUN(ALongHitchDoesNotFastForward);
    std::printf("%s\n", failures ? "TESTS FAILED" : "All tests passed");
    return failures ? 1 : 0;
}
