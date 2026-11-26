-- a migration is a sql file that changes the shape of the database
-- since this is the first migration file we are assuming our db is fresh
-- there is no structure in our db yet so were going to make tables and columns

CREATE TABLE tasks (
    id BIGSERIAL PRIMARY KEY,
    title TEXT NOT NULL,
    done BOOLEAN NOT NULL DEFAULT FALSE
)
