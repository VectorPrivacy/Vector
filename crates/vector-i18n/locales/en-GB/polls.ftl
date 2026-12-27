### Polls in Community channels.

# The attach menu's tile that starts a poll.
composer-attach-poll = Poll

## Making a poll

poll-create = Create Poll
poll-question = Question
poll-question-placeholder = Ask a question...
poll-answers = Answers
# $number is the answer's place in the list, from 1.
poll-answer-placeholder = Answer { $number }
poll-add-answer = Add Answer
# Takes an answer out of the poll being made. $number is its place in the list, from 1.
poll-remove-answer = Remove answer { $number }
poll-multiple = Allow multiple answers
poll-multiple-desc = Members can pick more than one
poll-duration = Duration
# A poll's length in days, on a small chip. $days is the number of days.
poll-days = { $days ->
    [one] { $days } day
   *[other] { $days } days
}
# The duration chip for a poll that never closes.
poll-no-end = No end
poll-visible-note = Members can see who voted for what.
poll-post = Post Poll
poll-posting = Posting...
poll-needs-two = A poll needs a question and at least two answers.

## A poll on a Forum post

# A button on the New Post page, and the dialog's button that puts the poll on the post.
poll-add-to-post = Add Poll
# Tooltip on the poll already put on a new post: press to change it.
poll-change = Change poll
# Tooltip on the button that takes the poll off a new post.
poll-remove = Remove poll
# In the dialog that makes a post's poll, in place of a question box.
poll-title-asks = Your post's title is the question.
poll-post-needs-two = A poll needs at least two answers.
# Ends a post's text for people on apps that can't show its poll. Vector itself hides it.
poll-post-note = 📊 This post has a poll. Open it in the latest version of Vector to vote.
poll-title-fixed = A poll's title can't be changed.

## A poll in the timeline

poll-label = Poll
poll-label-multiple = Poll · Multiple choice
# $count is how many people voted.
poll-votes = { $count ->
    [one] { $count } vote
   *[other] { $count } votes
}
poll-vote = Vote
# Tooltip on a poll's vote count, which opens who voted for each answer.
poll-see-voters = See who voted
# Under an answer in the voter list when nobody picked it.
poll-no-voters = No votes yet
poll-voting = Voting...
poll-ended = Ended
# How long a poll stays open, as a short span such as "3d" or "5h". $span is that span.
poll-ends-in = Ends in { $span }
poll-select-one = Pick one answer
poll-select-many = Pick one or more answers

## Errors from voting

poll-already-voted = You've already voted in this poll
poll-closed = This poll has ended
poll-pick-first = Pick an answer first
poll-vote-denied = You can't vote in this channel
poll-missing = That poll isn't here any more
