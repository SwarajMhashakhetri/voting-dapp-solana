import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Voting } from "../target/types/voting";
import { PublicKey } from "@solana/web3.js";

describe("voting", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.Voting as Program<Voting>;

  it("Initialize Poll!", async () => {
    // Add your test here.
    const tx = await program.methods.initializePoll(
      new anchor.BN(1), 
      "Test Poll",
      "This is a test Poll",
      new anchor.BN(0),
      new anchor.BN(1751227894),
    ).rpc();
    console.log("Your Initialize Poll signature", tx);
  });



  it("Initialize Candidate!", async () => {

    const pollIdBuffer = new anchor.BN(1).toArrayLike(Buffer, "le",8)

    const [pollPDA, pollPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("poll"), pollIdBuffer],
      program.programId
    )

    const tx = await program.methods.initializeCandidate(
      new anchor.BN(1), 
      "Swarnim",
    
    ).accounts({
       //@ts-ignore
      poll: pollPDA
    }
    ).rpc();
    console.log("Your Vote signature", tx);
  });




  it("Vote", async () => {
  
      const pollIdBuffer = new anchor.BN(1).toArrayLike(Buffer, "le",8)

    const [pollPDA, pollPDABump] = PublicKey.findProgramAddressSync(

      [Buffer.from("poll"), pollIdBuffer],
      program.programId
    )

    const candidate = "Swarnim"
    const [candidatePDA,candidatePDABump ] = PublicKey.findProgramAddressSync ([pollIdBuffer,Buffer.from(candidate)], program.programId)

    const tx = await program.methods.vote(
     new anchor.BN(1),
     candidate
    ).accounts({
      //@ts-ignore
      poll: pollPDA,
      candidate: candidatePDA,
      signer: anchor.AnchorProvider.env().publicKey
    }).rpc();
    console.log("Your Initialize Poll signature", tx);
  });


});
