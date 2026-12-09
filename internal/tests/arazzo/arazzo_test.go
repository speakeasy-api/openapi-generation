package arazzo

import (
	"testing"

	"github.com/stretchr/testify/require"
)

func TestCreateArazzoDocVersion(t *testing.T) {
	doc := createArazzoDoc("Tests", "openapi.yaml")
	require.Equal(t, "1.0.1", doc.Arazzo)
}
