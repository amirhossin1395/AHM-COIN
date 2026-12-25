// Command ahm-archive-inspector reads AHMCOIN local chain archives.
// It verifies the archive checksum and reports metadata. It is not a
// consensus validator and does not replace Rust block replay.
package main

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os"
)

const (
	expectedChainID = "ahmcoin-local-testnet-v0"
	archiveVersion  = 2
	maxArchiveBytes = 256 << 20
)

type account struct {
	Balance json.Number `json:"balance"`
	Nonce   uint64      `json:"nonce"`
}
type ledger struct {
	Accounts map[string]account `json:"accounts"`
	AppliedTransactions []string `json:"applied_transactions"`
	TreasuryBalance json.Number `json:"treasury_balance"`
	ProducerFeePercent uint8 `json:"producer_fee_percent"`
}
type signedPayload struct {
	ChainID string `json:"chain_id"`
	Sender string `json:"sender"`
	Recipient string `json:"recipient"`
	Amount json.Number `json:"amount"`
	Nonce uint64 `json:"nonce"`
	Fee json.Number `json:"fee"`
}
type signedTransaction struct {
	Payload signedPayload `json:"payload"`
	PublicKey string `json:"public_key"`
	Signature string `json:"signature"`
	TxID string `json:"txid"`
}
type blockHeader struct {
	Height uint64 `json:"height"`
	PreviousHash string `json:"previous_hash"`
	Timestamp uint64 `json:"timestamp"`
	Producer string `json:"producer"`
}
type block struct {
	Header blockHeader `json:"header"`
	Transactions []signedTransaction `json:"transactions"`
}
type archivePayload struct {
	FormatVersion uint32 `json:"format_version"`
	ChainID string `json:"chain_id"`
	GenesisLedger ledger `json:"genesis_ledger"`
	GenesisHash string `json:"genesis_hash"`
	GenesisTimestamp uint64 `json:"genesis_timestamp"`
	Blocks []block `json:"blocks"`
	Height uint64 `json:"height"`
	TipHash string `json:"tip_hash"`
	LastTimestamp uint64 `json:"last_timestamp"`
}
type archiveFile struct {
	Payload archivePayload `json:"payload"`
	Checksum string `json:"checksum"`
}
type report struct {
	ChainID string `json:"chain_id"`
	ArchiveVersion uint32 `json:"archive_version"`
	Height uint64 `json:"height"`
	BlockCount int `json:"block_count"`
	TransactionCount int `json:"transaction_count"`
	AccountCount int `json:"genesis_account_count"`
	GenesisTimestamp uint64 `json:"genesis_timestamp"`
	LastTimestamp uint64 `json:"last_timestamp"`
	TipHash string `json:"tip_hash"`
	ChecksumVerified bool `json:"checksum_verified"`
	ReplayVerified bool `json:"replay_verified"`
	ConsensusValidated bool `json:"consensus_validated"`
}

func inspect(reader io.Reader) (report, error) {
	raw, err := io.ReadAll(io.LimitReader(reader, maxArchiveBytes+1))
	if err != nil { return report{}, err }
	if len(raw) == 0 { return report{}, errors.New("empty archive") }
	if len(raw) > maxArchiveBytes { return report{}, errors.New("archive exceeds 256 MiB limit") }

	var archive archiveFile
	if err := json.Unmarshal(raw, &archive); err != nil {
		return report{}, fmt.Errorf("invalid archive JSON: %w", err)
	}
	p := archive.Payload
	if p.FormatVersion != archiveVersion { return report{}, fmt.Errorf("unsupported archive version: %d", p.FormatVersion) }
	if p.ChainID != expectedChainID { return report{}, fmt.Errorf("wrong chain ID: %s", p.ChainID) }

	// Struct field order mirrors the Rust serde archive payload. Amounts use
	// json.Number so large integer values are never rounded through float64.
	canonical, err := json.Marshal(p)
	if err != nil { return report{}, fmt.Errorf("cannot encode archive payload: %w", err) }
	digest := sha256.Sum256(canonical)
	if hex.EncodeToString(digest[:]) != archive.Checksum {
		return report{}, errors.New("archive checksum mismatch")
	}
	if p.Height != uint64(len(p.Blocks)) {
		return report{}, errors.New("height does not match archived block count")
	}
	lastTimestamp := p.GenesisTimestamp
	txCount := 0
	for i, b := range p.Blocks {
		if b.Header.Height != uint64(i+1) {
			return report{}, fmt.Errorf("non-sequential block height at index %d", i)
		}
		if b.Header.Timestamp <= lastTimestamp {
			return report{}, fmt.Errorf("non-increasing timestamp at block %d", b.Header.Height)
		}
		if len(b.Transactions) == 0 {
			return report{}, fmt.Errorf("empty block at height %d", b.Header.Height)
		}
		for _, tx := range b.Transactions {
			if tx.Payload.ChainID != expectedChainID {
				return report{}, fmt.Errorf("wrong transaction chain ID at block %d", b.Header.Height)
			}
		}
		txCount += len(b.Transactions)
		lastTimestamp = b.Header.Timestamp
	}
	if p.LastTimestamp != lastTimestamp {
		return report{}, errors.New("last timestamp metadata mismatch")
	}
	return report{
		ChainID: p.ChainID, ArchiveVersion: p.FormatVersion, Height: p.Height,
		BlockCount: len(p.Blocks), TransactionCount: txCount,
		AccountCount: len(p.GenesisLedger.Accounts),
		GenesisTimestamp: p.GenesisTimestamp, LastTimestamp: p.LastTimestamp,
		TipHash: p.TipHash, ChecksumVerified: true,
		ReplayVerified: false, ConsensusValidated: false,
	}, nil
}

func main() {
	if len(os.Args) != 2 {
		fmt.Fprintln(os.Stderr, "usage: ahm-archive-inspector <chain-archive.json>")
		os.Exit(2)
	}
	file, err := os.Open(os.Args[1])
	if err != nil { fatal(err) }
	defer file.Close()
	result, err := inspect(file)
	if err != nil { fatal(err) }
	encoder := json.NewEncoder(os.Stdout)
	encoder.SetIndent("", "  ")
	if err := encoder.Encode(result); err != nil { fatal(err) }
}
func fatal(err error) {
	fmt.Fprintln(os.Stderr, "archive inspection failed:", err)
	os.Exit(1)
}
