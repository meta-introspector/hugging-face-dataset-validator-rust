#!/bin/bash
# Query parquet files with datafusion-cli

set -e

PARQUET_FILE="$1"
QUERY="$2"

if [ -z "$PARQUET_FILE" ] || [ -z "$QUERY" ]; then
    echo "Usage: $0 <parquet_file> <query>"
    echo ""
    echo "Example:"
    echo "  $0 data.parquet 'SELECT * FROM data LIMIT 10'"
    exit 1
fi

if [ ! -f "$PARQUET_FILE" ]; then
    echo "Error: File not found: $PARQUET_FILE"
    exit 1
fi

# Create temp SQL file
TEMP_SQL=$(mktemp)
trap "rm -f $TEMP_SQL" EXIT

# Write query with table registration
cat > "$TEMP_SQL" << EOF
CREATE EXTERNAL TABLE data 
STORED AS PARQUET 
LOCATION '$PARQUET_FILE';

$QUERY
EOF

echo "🔍 Querying: $PARQUET_FILE"
echo "📝 Query: $QUERY"
echo ""

# Run query
~/.cargo/bin/datafusion-cli -f "$TEMP_SQL"
