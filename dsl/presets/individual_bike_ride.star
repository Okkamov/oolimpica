# Preset: Individual Bike Training Ride
# Type: Individual, Closed, Local, Unlimited time
#
# A basic individual cycling training activity.
# The athlete tracks their ride using smartphone GPS.
# Scoring is based on distance covered.

activity = Activity(
    sport = Sport("Cycling"),
    name = "Individual Bike Training Ride",
    description = "Track your personal cycling training ride. Record your route, speed, and distance.",
    activity_type = ActivityType.INDIVIDUAL,
    openness = Openness.CLOSED,
    locality = Locality.LOCAL,
    time_constraint = TimeConstraint(type = TimeConstraintType.UNBOUNDED),
)

activity.add_role("athlete", min = 1, max = 1)

activity.add_data_source(DataSource.SMARTPHONE_GPS, role = "athlete")
activity.add_data_source(DataSource.FILE_UPLOAD)  # GPX/FIT import

activity.scoring = ScoringRule(
    parameters = [
        ScoreParameter("distance_km", type = "float", unit = "km"),
        ScoreParameter("elapsed_time", type = "duration", unit = "seconds"),
        ScoreParameter("avg_speed", type = "float", unit = "km/h"),
        ScoreParameter("elevation_gain", type = "float", unit = "m"),
    ],
    rank_by = "distance_km",
    rank_order = RankOrder.DESC,
)

activity.map_config = MapConfig(
    base_layer = MapBaseLayer.OSM,
    # No predefined route — athlete creates their own
)
