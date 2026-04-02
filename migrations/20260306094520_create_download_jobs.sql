
CREATE TABLE download_jobs (
    id SERIAL PRIMARY KEY,
    symbol TEXT NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    created_at TIMESTAMPTZ DEFAULT now()
);

CREATE INDEX idx_download_jobs_status
ON download_jobs(status);