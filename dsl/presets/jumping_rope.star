# Preset: Jumping Rope
# Type: Individual, Open, Global, Unlimited time
#
# A global jumping rope challenge. Athletes count their jumps
# and compete on the global leaderboard.

activity = Activity(
    sport = Sport("Jump Rope"),
    name = "Jumping Rope Challenge",
    description = "Count your rope jumps and compete on the global leaderboard. Open to everyone, anywhere.",
    activity_type = ActivityType.INDIVIDUAL,
    openness = Openness.OPEN,
    locality = Locality.GLOBAL,
    time_constraint = TimeConstraint(type = TimeConstraintType.UNBOUNDED),
)

activity.add_role("athlete", min = 1, max = 1)

activity.add_data_source(DataSource.SMARTPHONE_GPS, role = "athlete")  # For session tracking
activity.add_data_source(DataSource.SENSOR)  # Smart jump rope counter

activity.scoring = ScoringRule(
    parameters = [
        ScoreParameter("total_jumps", type = "int", unit = "count"),
        ScoreParameter("elapsed_time", type = "duration", unit = "seconds"),
        ScoreParameter("jumps_per_minute", type = "float", unit = "jpm"),
        ScoreParameter("max_streak", type = "int", unit = "count"),
    ],
    rank_by = "total_jumps",
    rank_order = RankOrder.DESC,
)
