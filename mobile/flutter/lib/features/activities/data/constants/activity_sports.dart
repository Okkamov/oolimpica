class ActivitySportOption {
  const ActivitySportOption({
    required this.id,
    required this.name,
  });

  final String id;
  final String name;
}

const activitySports = <ActivitySportOption>[
  ActivitySportOption(
    id: '00000000-0000-4000-8000-000000000001',
    name: 'Running',
  ),
  ActivitySportOption(
    id: '00000000-0000-4000-8000-000000000002',
    name: 'Cycling',
  ),
  ActivitySportOption(
    id: '00000000-0000-4000-8000-000000000003',
    name: 'Swimming',
  ),
  ActivitySportOption(
    id: '00000000-0000-4000-8000-000000000004',
    name: 'Walking',
  ),
  ActivitySportOption(
    id: '00000000-0000-4000-8000-000000000005',
    name: 'Hiking',
  ),
  ActivitySportOption(
    id: '00000000-0000-4000-8000-000000000006',
    name: 'Custom',
  ),
];
