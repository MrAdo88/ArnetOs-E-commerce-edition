CREATE TABLE IF NOT EXISTS brain_catalog (
    topic TEXT PRIMARY KEY,
    keywords TEXT NOT NULL,
    explanation TEXT NOT NULL
);
INSERT OR IGNORE INTO brain_catalog(topic, keywords, explanation) VALUES
    ('photosynthesis', 'fotosynthese photosynthesis', 'Plants use light energy to make sugars from water and carbon dioxide during photosynthesis. Oxygen is released.'),
    ('percent', 'procent percentage percent procenten', 'One percent means one hundredth. To find p percent of an amount, multiply the amount by p and divide by 100.'),
    ('seasons', 'seizoenen seasons jaargetijden', 'Earth has seasons because its axis is tilted. As Earth orbits the Sun, the angle and duration of sunlight change in each hemisphere.'),
    ('binary', 'binair binary tweetallig', 'The binary number system uses digits 0 and 1. From right to left, each place is worth twice the previous place.'),
    ('water-cycle', 'waterkringloop watercyclus', 'Water evaporates, condenses into droplets, and returns to the surface as precipitation. Some water flows into rivers or seeps into the ground.');
