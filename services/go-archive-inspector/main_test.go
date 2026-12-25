package main

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"strings"
	"testing"
)

func archiveFixture(t *testing.T) string {
	t.Helper()
	payload := archivePayload{
		FormatVersion: archiveVersion,
		ChainID: expectedChainID,
		GenesisLedger: ledger{
			Accounts: map[string]account{"ahm1alice": {Balance: json.Number("1000"), Nonce: 0}},
			AppliedTransactions: []string{},
			TreasuryBalance: json.Number("0"),
			ProducerFeePercent: 70,
		},
		GenesisHash: strings.Repeat("0", 64),
		GenesisTimestamp: 100,
		Blocks: []block{{
			Header: blockHeader{Height: 1, PreviousHash: strings.Repeat("0", 64), Timestamp: 101, Producer: "ahm1producer"},
			Transactions: []signedTransaction{{
				Payload: signedPayload{ChainID: expectedChainID, Sender: "ahm1alice", Recipient: "ahm1bob", Amount: json.Number("10"), Nonce: 0, Fee: json.Number("1")},
				PublicKey: strings.Repeat("a", 64), Signature: strings.Repeat("b", 128), TxID: strings.Repeat("c", 64),
			}},
		}},
		Height: 1, TipHash: strings.Repeat("d", 64), LastTimestamp: 101,
	}
	canonical, err := json.Marshal(payload)
	if err != nil { t.Fatal(err) }
	digest := sha256.Sum256(canonical)
	archive := archiveFile{Payload: payload, Checksum: hex.EncodeToString(digest[:])}
	raw, err := json.Marshal(archive)
	if err != nil { t.Fatal(err) }
	return string(raw)
}

func TestInspectValidArchiveReportsLimitsHonestly(t *testing.T) {
	got, err := inspect(strings.NewReader(archiveFixture(t)))
	if err != nil { t.Fatal(err) }
	if got.Height != 1 || got.BlockCount != 1 || got.TransactionCount != 1 {
		t.Fatalf("unexpected report: %+v", got)
	}
	if !got.ChecksumVerified || got.ReplayVerified || got.ConsensusValidated {
		t.Fatalf("incorrect verification flags: %+v", got)
	}
}
func TestInspectRejectsTamperedArchive(t *testing.T) {
	raw := strings.Replace(archiveFixture(t), "ahm1bob", "ahm1eve", 1)
	if _, err := inspect(strings.NewReader(raw)); err == nil {
		t.Fatal("expected checksum mismatch")
	}
}
func TestInspectRejectsWrongChain(t *testing.T) {
	raw := archiveFixture(t)
	raw = strings.Replace(raw, expectedChainID, "another-chain", 1)
	if _, err := inspect(strings.NewReader(raw)); err == nil {
		t.Fatal("expected wrong chain or checksum error")
	}
}
func TestInspectRejectsHeightMismatch(t *testing.T) {
	raw := archiveFixture(t)
	raw = strings.Replace(raw, \`"height":1\`, \`"height":2\`, 1)
	if _, err := inspect(strings.NewReader(raw)); err == nil {
		t.Fatal("expected checksum or height mismatch")
	}
}
