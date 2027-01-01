# Adaptateur de JMAP-TestSuite (Fastmail) pour l'hôte lyxal-groupware : chaque compte neuf est
# demandé au port `accounts` de l'essai `jmaptest_server`. Les comptes ne se partagent pas
# (`pool_account_pair` absent : la suite saute ces cas).
package Lyxal;
use Moose;
with 'JMAP::TestSuite::ServerAdapter';

use IO::Socket::INET;
use JSON qw(decode_json);

has base_uri => (is => 'ro', required => 1);
has accounts => (is => 'ro', required => 1);

sub pristine_account {
  my ($self) = @_;
  my $socket = IO::Socket::INET->new(PeerAddr => '127.0.0.1', PeerPort => $self->accounts)
    or die "port des comptes fermé : $!\n";
  my $line = <$socket> // die "aucun compte rendu\n";
  return Lyxal::Account->new({ server => $self, %{ decode_json($line) } });
}

sub any_account { $_[0]->pristine_account }

package Lyxal::Account {
  use Moose;
  with 'JMAP::TestSuite::Account';

  use JMAP::TestSuite::JMAP::Tester::WithSugar;
  use JSON qw(decode_json);
  use LWP::UserAgent;
  use MIME::Base64 qw(encode_base64);

  has [qw(username password)] => (is => 'ro', required => 1);

  sub authenticated_tester {
    my ($self) = @_;
    my $basic = 'Basic ' . encode_base64($self->username . ':' . $self->password, '');
    my $url = $self->server->base_uri . '/.well-known/jmap';
    my $http = LWP::UserAgent->new;
    $http->default_header(Authorization => $basic);
    my $reply = $http->get($url);
    die 'session : ' . $reply->status_line . "\n" unless $reply->is_success;
    my $session = decode_json($reply->decoded_content);
    my $tester = JMAP::TestSuite::JMAP::Tester::WithSugar->new({
      authentication_uri => $url,
      api_uri            => $session->{apiUrl},
      upload_uri         => $session->{uploadUrl},
      download_uri       => $session->{downloadUrl},
    });
    $tester->ua->set_default_header(Authorization => $basic);
    $tester->default_using([ sort keys %{ $session->{capabilities} } ]);
    return $tester;
  }
}

1;
