use std::path::Path;
use std::process::Stdio;

use anyhow::Context;
use async_trait::async_trait;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;
use tokio::time::{timeout, Duration};

use super::{AnalysisLine, AnalysisResult, UciEngine};
use crate::domain::{Board, Move, PieceType, Square};

const ENGINE_TIMEOUT: Duration = Duration::from_secs(30);

/// Parsed info from a single `info` line
#[derive(Debug, Clone)]
struct ParsedInfo {
    score_cp: Option<f64>,
    score_mate: Option<i32>,
    pv: Vec<String>,
    depth: Option<u8>,
    multipv: Option<u8>,
}

/// Messages sent to the engine actor
enum EngineCommand {
    Analyze {
        fen: String,
        depth: u8,
        lines: u8,
        response_tx: mpsc::Sender<anyhow::Result<AnalysisResult>>,
    },
    CalculateBestMove {
        fen: String,
        depth: u8,
        response_tx: mpsc::Sender<anyhow::Result<Move>>,
    },
    Shutdown,
}

/// Actor that manages UCI engine communication.
///
/// The actor owns the engine child process and runs a message loop
/// that processes one command at a time.
pub struct UciEngineActor {
    command_tx: mpsc::Sender<EngineCommand>,
    ready: bool,
}

impl UciEngineActor {
    /// Create a new UCI engine actor, spawning the engine process and
    /// initializing it with the UCI handshake.
    pub async fn new(engine_path: &Path) -> anyhow::Result<Self> {
        let mut child = Command::new(engine_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .with_context(|| format!("Failed to spawn UCI engine at {:?}", engine_path))?;

        let stdin = child.stdin.take().expect("Failed to take stdin");
        let stdout = child.stdout.take().expect("Failed to take stdout");

        let (command_tx, command_rx) = mpsc::channel(16);

        // Spawn the message loop task
        tokio::spawn(Self::message_loop(child, stdin, stdout, command_rx));

        let actor = Self {
            command_tx,
            ready: true,
        };

        Ok(actor)
    }

    /// Send an analyze request to the engine actor
    pub async fn analyze(
        &self,
        fen: &str,
        depth: u8,
        lines: u8,
    ) -> anyhow::Result<AnalysisResult> {
        let (response_tx, mut response_rx) = mpsc::channel(1);

        self.command_tx
            .send(EngineCommand::Analyze {
                fen: fen.to_string(),
                depth,
                lines,
                response_tx,
            })
            .await
            .context("Engine actor channel closed")?;

        match timeout(ENGINE_TIMEOUT, response_rx.recv()).await {
            Ok(Some(result)) => result,
            Ok(None) => anyhow::bail!("Engine actor dropped response channel"),
            Err(_) => anyhow::bail!("Engine analysis timed out"),
        }
    }

    /// Send a calculate-best-move request to the engine actor
    pub async fn calculate_best_move(&self, fen: &str, depth: u8) -> anyhow::Result<Move> {
        let (response_tx, mut response_rx) = mpsc::channel(1);

        self.command_tx
            .send(EngineCommand::CalculateBestMove {
                fen: fen.to_string(),
                depth,
                response_tx,
            })
            .await
            .context("Engine actor channel closed")?;

        match timeout(ENGINE_TIMEOUT, response_rx.recv()).await {
            Ok(Some(result)) => result,
            Ok(None) => anyhow::bail!("Engine actor dropped response channel"),
            Err(_) => anyhow::bail!("Engine best-move calculation timed out"),
        }
    }

    /// Shut down the engine actor
    pub async fn shutdown(&self) -> anyhow::Result<()> {
        self.command_tx
            .send(EngineCommand::Shutdown)
            .await
            .map_err(|_| anyhow::anyhow!("Engine actor already shut down"))
    }

    /// The main message loop that processes engine commands.
    ///
    /// This loop reads from the command channel and communicates with the engine
    /// process via stdin/stdout. It processes one command at a time.
    async fn message_loop(
        mut child: Child,
        mut stdin: tokio::process::ChildStdin,
        stdout: tokio::process::ChildStdout,
        mut command_rx: mpsc::Receiver<EngineCommand>,
    ) {
        let mut reader = BufReader::new(stdout);

        // Perform UCI handshake
        if let Err(e) = Self::init_engine(&mut stdin, &mut reader).await {
            tracing::error!("Failed to initialize UCI engine: {}", e);
            let _ = child.kill().await;
            return;
        }

        // Process commands one at a time
        while let Some(cmd) = command_rx.recv().await {
            match cmd {
                EngineCommand::Analyze {
                    fen,
                    depth,
                    lines,
                    response_tx,
                } => {
                    let result =
                        Self::do_analyze(&mut stdin, &mut reader, &fen, depth, lines).await;
                    let _ = response_tx.send(result).await;
                }
                EngineCommand::CalculateBestMove {
                    fen,
                    depth,
                    response_tx,
                } => {
                    let result = Self::do_calculate_best_move(&mut stdin, &mut reader, &fen, depth)
                        .await;
                    let _ = response_tx.send(result).await;
                }
                EngineCommand::Shutdown => {
                    let _ = stdin.write_all(b"quit\n").await;
                    let _ = stdin.flush().await;
                    break;
                }
            }
        }

        // Clean up
        let _ = child.kill().await;
    }

    /// Initialize the engine with UCI handshake
    async fn init_engine(
        stdin: &mut tokio::process::ChildStdin,
        reader: &mut BufReader<tokio::process::ChildStdout>,
    ) -> anyhow::Result<()> {
        // Send "uci" command
        stdin.write_all(b"uci\n").await?;
        stdin.flush().await?;

        // Wait for "uciok"
        Self::read_until(reader, "uciok", Duration::from_secs(10)).await?;

        // Send "isready" command
        stdin.write_all(b"isready\n").await?;
        stdin.flush().await?;

        // Wait for "readyok"
        Self::read_until(reader, "readyok", Duration::from_secs(10)).await?;

        Ok(())
    }

    /// Read lines from the engine until we see a line containing the target string
    async fn read_until(
        reader: &mut BufReader<tokio::process::ChildStdout>,
        target: &str,
        timeout_duration: Duration,
    ) -> anyhow::Result<()> {
        let result = timeout(timeout_duration, async {
            let mut line = String::new();
            loop {
                line.clear();
                let bytes = reader.read_line(&mut line).await?;
                if bytes == 0 {
                    return Err(anyhow::anyhow!("Engine process terminated unexpectedly"));
                }
                if line.trim() == target {
                    return Ok(());
                }
            }
        })
        .await;

        result.context("Timed out waiting for engine response")?
    }

    /// Perform analysis: send position + go depth, collect info and bestmove lines
    async fn do_analyze(
        stdin: &mut tokio::process::ChildStdin,
        reader: &mut BufReader<tokio::process::ChildStdout>,
        fen: &str,
        depth: u8,
        lines: u8,
    ) -> anyhow::Result<AnalysisResult> {
        // Set MultiPV if more than one line requested
        if lines > 1 {
            let set_cmd = format!("setoption name MultiPV value {}\n", lines);
            stdin.write_all(set_cmd.as_bytes()).await?;
            stdin.flush().await?;
            // Some engines need a moment to process option changes; send isready
            stdin.write_all(b"isready\n").await?;
            stdin.flush().await?;
            Self::read_until(reader, "readyok", Duration::from_secs(5)).await?;
        } else {
            // Reset MultiPV to 1
            let set_cmd = format!("setoption name MultiPV value 1\n");
            stdin.write_all(set_cmd.as_bytes()).await?;
            stdin.flush().await?;
            stdin.write_all(b"isready\n").await?;
            stdin.flush().await?;
            Self::read_until(reader, "readyok", Duration::from_secs(5)).await?;
        }

        // Send position
        let position_cmd = format!("position fen {}\n", fen);
        stdin.write_all(position_cmd.as_bytes()).await?;
        stdin.flush().await?;

        // Send go depth
        let go_cmd = format!("go depth {}\n", depth);
        stdin.write_all(go_cmd.as_bytes()).await?;
        stdin.flush().await?;

        // Read info lines and bestmove
        let mut info_lines: Vec<ParsedInfo> = Vec::new();
        let mut bestmove_uci: Option<String> = None;

        let mut line = String::new();
        loop {
            line.clear();
            let bytes = reader.read_line(&mut line).await?;
            if bytes == 0 {
                return Err(anyhow::anyhow!("Engine process terminated during analysis"));
            }

            let trimmed = line.trim();

            if trimmed.starts_with("info") {
                if let Some(info) = parse_uci_info(trimmed) {
                    info_lines.push(info);
                }
            } else if trimmed.starts_with("bestmove") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    bestmove_uci = Some(parts[1].to_string());
                }
                break;
            }
        }

        let bestmove_str =
            bestmove_uci.ok_or_else(|| anyhow::anyhow!("Engine did not return bestmove"))?;

        // Parse the board from FEN to convert UCI moves
        let board = Board::from_fen(fen)
            .map_err(|_| anyhow::anyhow!("Invalid FEN string for analysis"))?;

        let best_move = parse_uci_move(&bestmove_str, &board)
            .ok_or_else(|| anyhow::anyhow!("Failed to parse engine bestmove: {}", bestmove_str))?;

        // Group info lines by multipv index, keeping the one with the highest depth for each
        let num_lines = lines as usize;
        let mut best_info_per_line: Vec<Option<ParsedInfo>> = vec![None; num_lines];

        for info in info_lines {
            let idx = info.multipv.unwrap_or(1) as usize;
            if idx == 0 || idx > num_lines {
                continue;
            }
            let slot = &mut best_info_per_line[idx - 1];
            match slot {
                None => {
                    *slot = Some(info);
                }
                Some(existing) => {
                    let new_depth = info.depth.unwrap_or(0);
                    let old_depth = existing.depth.unwrap_or(0);
                    if new_depth >= old_depth {
                        *slot = Some(info);
                    }
                }
            }
        }

        // Build AnalysisLine entries
        let mut multi_lines = Vec::new();
        let mut best_score = 0.0_f64;

        for (i, opt_info) in best_info_per_line.into_iter().enumerate() {
            if let Some(info) = opt_info {
                let score = compute_score(info.score_cp, info.score_mate);
                if i == 0 {
                    best_score = score;
                }

                // Parse PV moves
                let pv_moves = parse_pv_moves(&info.pv, &board);

                // The move for this line: use the first PV move if available,
                // otherwise try to extract from the PV UCI strings
                let mv = if let Some(first) = pv_moves.first() {
                    first.clone()
                } else {
                    continue;
                };

                multi_lines.push(AnalysisLine {
                    mv,
                    score,
                    pv: pv_moves,
                    depth: info.depth.unwrap_or(depth),
                });
            }
        }

        // The primary PV from line 1 (best line)
        let (primary_pv, primary_depth) = multi_lines
            .first()
            .map(|l| (l.pv.clone(), l.depth))
            .unwrap_or((vec![best_move.clone()], depth));

        Ok(AnalysisResult {
            best_move,
            score: best_score,
            pv: primary_pv,
            depth: primary_depth,
            multi_lines,
        })
    }

    /// Calculate best move: similar to analyze but returns just the best Move
    async fn do_calculate_best_move(
        stdin: &mut tokio::process::ChildStdin,
        reader: &mut BufReader<tokio::process::ChildStdout>,
        fen: &str,
        depth: u8,
    ) -> anyhow::Result<Move> {
        // Set MultiPV to 1
        stdin
            .write_all(b"setoption name MultiPV value 1\n")
            .await?;
        stdin.flush().await?;
        stdin.write_all(b"isready\n").await?;
        stdin.flush().await?;
        Self::read_until(reader, "readyok", Duration::from_secs(5)).await?;

        // Send position
        let position_cmd = format!("position fen {}\n", fen);
        stdin.write_all(position_cmd.as_bytes()).await?;
        stdin.flush().await?;

        // Send go depth
        let go_cmd = format!("go depth {}\n", depth);
        stdin.write_all(go_cmd.as_bytes()).await?;
        stdin.flush().await?;

        // Read until bestmove
        let mut bestmove_uci: Option<String> = None;
        let mut line = String::new();
        loop {
            line.clear();
            let bytes = reader.read_line(&mut line).await?;
            if bytes == 0 {
                return Err(anyhow::anyhow!(
                    "Engine process terminated during best move calculation"
                ));
            }
            let trimmed = line.trim();
            if trimmed.starts_with("bestmove") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    bestmove_uci = Some(parts[1].to_string());
                }
                break;
            }
        }

        let bestmove_str =
            bestmove_uci.ok_or_else(|| anyhow::anyhow!("Engine did not return bestmove"))?;

        let board = Board::from_fen(fen)
            .map_err(|_| anyhow::anyhow!("Invalid FEN string for analysis"))?;

        parse_uci_move(&bestmove_str, &board)
            .ok_or_else(|| anyhow::anyhow!("Failed to parse engine bestmove: {}", bestmove_str))
    }
}

/// UCI engine wrapper that implements the UciEngine trait
pub struct UciEngineImpl {
    actor: UciEngineActor,
}

impl UciEngineImpl {
    /// Create a new UciEngineImpl by spawning the engine at the given path
    pub async fn new(engine_path: &Path) -> anyhow::Result<Self> {
        let actor = UciEngineActor::new(engine_path).await?;
        Ok(Self { actor })
    }
}

#[async_trait]
impl UciEngine for UciEngineImpl {
    async fn analyze(&self, fen: &str, depth: u8, lines: u8) -> anyhow::Result<AnalysisResult> {
        self.actor.analyze(fen, depth, lines).await
    }

    async fn calculate_best_move(&self, fen: &str, depth: u8) -> anyhow::Result<Move> {
        self.actor.calculate_best_move(fen, depth).await
    }

    fn is_ready(&self) -> bool {
        self.actor.ready
    }
}

/// Compute a displayable score from centipawn and mate info.
/// Centipawn scores are divided by 100.0 to get pawn units.
/// Mate scores are represented as large positive/negative values.
fn compute_score(score_cp: Option<f64>, score_mate: Option<i32>) -> f64 {
    match (score_cp, score_mate) {
        (_, Some(mate_in)) => {
            if mate_in > 0 {
                // Mate in N for the side to move: very positive
                10000.0 - mate_in as f64
            } else {
                // Mated in N: very negative
                -10000.0 - mate_in as f64
            }
        }
        (Some(cp), _) => cp / 100.0,
        (None, None) => 0.0,
    }
}

/// Parse a sequence of UCI move strings on a given board into domain Moves
fn parse_pv_moves(pv_uci: &[String], initial_board: &Board) -> Vec<Move> {
    let mut board = initial_board.clone();
    let mut moves = Vec::new();

    for uci_str in pv_uci {
        if let Some(mv) = parse_uci_move(uci_str, &board) {
            board.make_move(mv.clone());
            moves.push(mv);
        } else {
            break;
        }
    }

    moves
}

/// Parse a UCI move string (e.g., "e2e4" or "e7e8q") into a Move
pub fn parse_uci_move(uci: &str, board: &Board) -> Option<Move> {
    if uci.len() < 4 {
        return None;
    }

    let from_str = &uci[0..2];
    let to_str = &uci[2..4];
    let promotion = if uci.len() > 4 {
        match uci[4..].chars().next()? {
            'q' => Some(PieceType::Queen),
            'r' => Some(PieceType::Rook),
            'b' => Some(PieceType::Bishop),
            'n' => Some(PieceType::Knight),
            _ => None,
        }
    } else {
        None
    };

    let from = Square::from_fen(from_str)?;
    let to = Square::from_fen(to_str)?;

    Some(Move::new(from, to, promotion))
}

/// Parse UCI info string to extract score, pv, depth, and multipv
fn parse_uci_info(line: &str) -> Option<ParsedInfo> {
    let mut score_cp = None;
    let mut score_mate = None;
    let mut pv = Vec::new();
    let mut depth = None;
    let mut multipv = None;

    let parts: Vec<&str> = line.split_whitespace().collect();
    let mut i = 0;

    while i < parts.len() {
        match parts[i] {
            "depth" if i + 1 < parts.len() => {
                depth = parts[i + 1].parse().ok();
                i += 1;
            }
            "multipv" if i + 1 < parts.len() => {
                multipv = parts[i + 1].parse().ok();
                i += 1;
            }
            "score" => {
                if i + 2 < parts.len() {
                    if parts[i + 1] == "cp" {
                        score_cp = parts[i + 2].parse().ok();
                        i += 2;
                    } else if parts[i + 1] == "mate" {
                        score_mate = parts[i + 2].parse().ok();
                        i += 2;
                    }
                }
            }
            "pv" => {
                pv = parts[i + 1..].iter().map(|s| s.to_string()).collect();
                break;
            }
            _ => {}
        }
        i += 1;
    }

    // We need at least a score or pv to be useful
    if score_cp.is_none() && score_mate.is_none() && pv.is_empty() {
        return None;
    }

    Some(ParsedInfo {
        score_cp,
        score_mate,
        pv,
        depth,
        multipv,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_uci_move_simple() {
        let board = Board::starting();
        let m = parse_uci_move("e2e4", &board).unwrap();
        assert_eq!(m.from(), Square::new(crate::domain::File::E, crate::domain::Rank::Two));
        assert_eq!(m.to(), Square::new(crate::domain::File::E, crate::domain::Rank::Four));
        assert_eq!(m.promotion(), None);
    }

    #[test]
    fn test_parse_uci_move_promotion() {
        let board = Board::starting();
        let m = parse_uci_move("e7e8q", &board).unwrap();
        assert_eq!(m.from(), Square::new(crate::domain::File::E, crate::domain::Rank::Seven));
        assert_eq!(m.to(), Square::new(crate::domain::File::E, crate::domain::Rank::Eight));
        assert_eq!(m.promotion(), Some(PieceType::Queen));
    }

    #[test]
    fn test_parse_uci_info_cp() {
        let info = parse_uci_info("info depth 20 seldepth 25 multipv 1 score cp 32 nodes 123456 nps 123456 pv e2e4 e7e5 g1f3").unwrap();
        assert_eq!(info.depth, Some(20));
        assert_eq!(info.multipv, Some(1));
        assert_eq!(info.score_cp, Some(32.0));
        assert_eq!(info.score_mate, None);
        assert_eq!(info.pv, vec!["e2e4", "e7e5", "g1f3"]);
    }

    #[test]
    fn test_parse_uci_info_mate() {
        let info = parse_uci_info("info depth 15 score mate 3 pv e2e4").unwrap();
        assert_eq!(info.depth, Some(15));
        assert_eq!(info.score_cp, None);
        assert_eq!(info.score_mate, Some(3));
    }

    #[test]
    fn test_compute_score_cp() {
        assert_eq!(compute_score(Some(32.0), None), 0.32);
        assert_eq!(compute_score(Some(-150.0), None), -1.5);
    }

    #[test]
    fn test_compute_score_mate() {
        // Mate in 3 for side to move
        assert_eq!(compute_score(None, Some(3)), 9997.0);
        // Mated in 5 (opponent mates in 5)
        assert_eq!(compute_score(None, Some(-5)), -9995.0);
    }
}
