<!-- pdf2md:added -->
[← Lecture 24 Notes](27a-lecture-24-notes.md) · [Contents](00-contents.md) · [Lecture 25: transcript](28-lecture-25-elementary-processes-in-qed-ii.md) · [Lecture 26 Notes →](29a-lecture-26-notes.md)

---

# Lecture 25 Notes

<sup>Lecture 25 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=I2vEKf7L0Y4), the text between them is rewritten from the [transcript](28-lecture-25-elementary-processes-in-qed-ii.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-25-may-10-2023"></a>Lecture 25 (May 10, 2023)

_Elementary processes in QED (II): crossing symmetry; Compton scattering, its amplitude, the new tricks for the unpolarized cross section (the fermion propagator, sums over photon polarizations and the Ward identity), and the result in the rest frame of the electron; physical implications: the Thomson cross section, the particle nature of light, inverse Compton scattering and the Sunyaev–Zeldovich effect._

<a id="s-25-1"></a>

## 25.1 A Question from Last Time

<sup>[▶ 0:11](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=11s)</sup>

Last time we calculated the total cross section for $`e^{+} e^{-} \to \mu^{+} \mu^{-}`$ and found that it contains a factor

<a id="eq-25.1"></a>

```math
\sigma_{\text{tot}} \propto \frac{\sqrt{1 - \frac{m'^{2}}{E^{2}}}}{\sqrt{1 - \frac{m^{2}}{E^{2}}}} \, ( \cdots ) , \qquad \text{(25.1)}
```

where $`m'`$ is the mass of the muon and $`m`$ the mass of the electron. This factor seems to blow up when $`E`$ decreases to $`m`$. In reality this never happens, because the muon is much heavier than the electron: the numerator goes to zero, and the process becomes impossible, long before. That is why nobody cares about it. But one can ask what would happen if the electron were heavier than the muon: then one reaches the zero of the denominator first, and the cross section blows up.

There is a simple mathematical reason. The cross section is defined by dividing by the flux, and the flux is the density times the velocity:

<a id="eq-25.2"></a>

```math
\frac{d \sigma}{d \Omega} \propto \frac{1}{\text{flux}} = \frac{1}{n \, v} . \qquad \text{(25.2)}
```

The density is the same, one particle per volume, but the velocity goes to zero exactly when $`E \to m`$. When the particles become very slow the flux becomes small, and the cross section big. At $`v = 0`$ itself the particles never meet and never scatter, so the divergence is never an issue. Still, it is a little funny: the cross section is supposed to measure the effective area of the interaction, and it is not clear why that should grow as the velocity decreases. The lecturer said he has no good physical explanation; the mathematical reason is the way the cross section is defined, through the flux.

<a id="s-25-2"></a>

## 25.2 Crossing Symmetry

<sup>[▶ 2:53](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=173s)</sup>

Consider two processes:

<a id="eq-25.3"></a>

```math
\text{(a)} \;\; e^{+} + e^{-} \to \mu^{+} + \mu^{-} , \qquad \text{(b)} \;\; e^{-} + \mu^{-} \to e^{-} + \mu^{-} . \qquad \text{(25.3)}
```

To lowest order only one diagram contributes to each:

![Figure 25.1](images/notes-lec25-fig1.svg)

_Figure 25.1: the diagrams of (a) and (b). In (a) the initial state (bottom) is $`e^{-} ( p_{1} , r_{1} )`$ and $`e^{+} ( p_{2} , \bar{r}_{2} )`$, the final state (top) $`\mu^{+} ( k_{2} , \bar{s}_{2} )`$ and $`\mu^{-} ( k_{1} , s_{1} )`$. In (b) the initial state is $`e^{-} ( p_{1} , r_{1} )`$ and $`\mu^{-} ( p_{2} , r_{2} )`$, the final state $`e^{-} ( k_{2} , s_{2} )`$ and $`\mu^{-} ( k_{1} , s_{1} )`$ (board at ▶ 7:50)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 7:50](images/notes-lec25-fig1.png)

</details>

The diagram of (b) is the diagram of (a) viewed sideways. The $`e^{+}`$ in the initial state of (a) becomes the $`e^{-}`$ in the final state of (b), and the $`\mu^{+}`$ in the final state of (a) becomes the $`\mu^{-}`$ in the initial state of (b). The labels are momenta and polarizations; a bar marks an antiparticle. We always take the momentum of an initial particle as going in and that of a final particle as going out, so moving a particle to the other side changes the sign of its momentum. In (a) we make the replacements

<a id="eq-25.4"></a>

```math
( p_{2} , \bar{r}_{2} ) \to ( - k_{2} , s_{2} ) , \qquad ( k_{2} , \bar{s}_{2} ) \to ( - p_{2} , r_{2} ) , \qquad \text{(25.4)}
```

and we get the process (b).

**25.2.1 Scalars**

<sup>[▶ 8:17](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=497s)</sup>

Forget the polarizations for a moment, as if these were scalar particles. Then the replacement is trivial: the only thing to do is to rename the momenta, and

<a id="eq-25.5"></a>

```math
\mathcal{M}_{a} ( p_{1} , - k_{2} ; k_{1} , - p_{2} ) = \mathcal{M}_{b} ( p_{1} , p_{2} ; k_{1} , k_{2} ) . \qquad \text{(25.5)}
```

**25.2.2 Fermions**

<sup>[▶ 9:52](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=592s)</sup>

For fermions we must also look at the wave functions associated with the external legs:

<a id="eq-25.6"></a>

```math
\begin{aligned} &\text{(a)} \quad ( p_{2} , \bar{r}_{2} ) : \; \bar{v}_{r_{2}} ( p_{2} ) \;\; ( e^{+} ) , \qquad ( k_{2} , \bar{s}_{2} ) : \; v_{s_{2}} ( k_{2} ) \;\; ( \mu^{+} ) , \\ &\text{(b)} \quad ( k_{2} , s_{2} ) : \; \bar{u}_{s_{2}} ( k_{2} ) \;\; ( e^{-} ) , \qquad ( p_{2} , r_{2} ) : \; u_{r_{2}} ( p_{2} ) \;\; ( \mu^{-} ) . \end{aligned} \qquad \text{(25.6)}
```

Renaming the labels does not turn a $`v`$ into a $`u`$: the wave functions are different, and the simple relation [(25.5)](#eq-25.5) does not work for fermions.

For the **unpolarized** situation it still works. There we sum $`| \mathcal{M} |^{2}`$ over all the spins, and each $`v`$ appears together with its $`\bar{v}`$. The sum over $`r_{2}`$, for example, gives the combination we used last time, and under the replacement $`p_{2} \to - k_{2}`$,

<a id="eq-25.7"></a>

```math
\sum_{r_{2}} v_{r_{2}} ( p_{2} ) \, \bar{v}_{r_{2}} ( p_{2} ) = - ( - i {p\!\!\!/}_{2} + m_{e} ) \;\to\; - ( i {k\!\!\!/}_{2} + m_{e} ) = - \sum_{s_{2}} u_{s_{2}} ( k_{2} ) \, \bar{u}_{s_{2}} ( k_{2} ) . \qquad \text{(25.7)}
```

So although the wave functions differ, after the spin sum we get the same answer up to a sign: **each replacement of momentum gives a "$`-`$"**. Here we replace two of them, and two minus signs give a plus. Hence

<a id="eq-25.8"></a>

```math
\boxed{ \; \sum_{\text{spin}} | \mathcal{M}_{a} |^{2} ( p_{1} , - k_{2} ; k_{1} , - p_{2} ) = \sum_{\text{spin}} | \mathcal{M}_{b} |^{2} ( p_{1} , p_{2} ; k_{1} , k_{2} ) \; } \qquad (\ast) \qquad \text{(25.8)}
```

There is a simple relation between the spin-summed squared amplitudes of the two processes: we just rename the momenta. Once one of them is calculated, the other follows immediately.

> [!NOTE]
> **Note by Claude.** In the course's normalization the spin sums carry an overall factor $`i`$: $`\sum_{s} u_{s} \bar{u}_{s} = i ( i {k\!\!\!/} + m )`$ and $`\sum_{s} v_{s} \bar{v}_{s} = - i ( - i {k\!\!\!/} + m )`$ ([problem set 8](53-problem-set-8.md), equations (15) and (16); [Lecture 16 Notes](19a-lecture-16-notes.md), (16.23)). [(25.7)](#eq-25.7) is as on the board, without this factor on either side; with it the relation is the same, $`\sum_{r} v_{r} ( p ) \bar{v}_{r} ( p ) \big|_{p \to - k} = - \sum_{s} u_{s} ( k ) \bar{u}_{s} ( k )`$.

For **polarized** amplitudes the wave functions are different, but by choosing an appropriate basis of the spinors one can still directly equate the amplitudes. We will not go into this.

**25.2.3 Why It Works**

<sup>[▶ 18:41](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=1121s)</sup>

The relation $`(\ast)`$, [(25.8)](#eq-25.8), is called **crossing symmetry**. Calling it a symmetry is a misnomer, so the word belongs in quotation marks: it is not a symmetry, only a relation between the amplitudes of different processes.

The relation comes from a simple fact. The fermion field $`\psi`$ has the structure $`a + b^{\dagger}`$, so it can either annihilate an initial particle or create a final antiparticle. Acting to the right, $`a`$ annihilates a particle in the initial state; acting to the left it becomes $`a^{\dagger}`$, and the same field then creates an antiparticle in the final state. In general,

<a id="eq-25.9"></a>

```math
X + a \to Y \quad \text{can be related to} \quad X \to Y + \bar{a} , \qquad \text{(25.9)}
```

where $`X`$ and $`Y`$ are some collections of particles and $`a`$ is some particle.

From the questions:

- In this example there is one field for the electron and one for the muon.
- One may picture $`X + a \to Y`$ heuristically as $`X \to Y + \bar{a}`$ followed by something happening to $`\bar{a}`$, but the statement is simpler than that.
- Crossing does not say that something can come out of nothing: one must change the momenta, exchanging initial and final ones. The two processes are not the same; the amplitude of one process at one set of momenta equals the amplitude of the other process at another set of momenta.

<a id="s-25-3"></a>

## 25.3 Compton Scattering

<sup>[▶ 24:50](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=1490s)</sup>

Compton scattering,

<a id="eq-25.10"></a>

```math
\gamma + e^{-} \to \gamma + e^{-} , \qquad \text{(25.10)}
```

played a very important role in the early days of physics: it was one of the early experiments showing that the microscopic world is governed by quantum mechanics rather than classical mechanics. A photon hits an electron, and a photon and an electron come out.

**25.3.1 The Diagrams**

<sup>[▶ 25:31](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=1531s)</sup>

Follow the trajectory of the electron. In the simplest diagram it absorbs the incoming photon at one point and emits the outgoing photon at a later point. On the electron line the arrow is the charge arrow; on the photon lines the arrows are just momenta. But there are two diagrams: the electron can also first emit the outgoing photon and then absorb the incoming one, and the two are not the same.

![Figure 25.2](images/notes-lec25-fig2.svg)

_Figure 25.2: the two diagrams of Compton scattering. The electron comes in with $`( p_{1} , r_{1} )`$ and goes out with $`( k_{1} , s_{1} )`$; the photon comes in with $`( p_{2} , \alpha_{1} )`$ and goes out with $`( k_{2} , \alpha_{2} )`$. In the first diagram the incoming photon attaches at the vertex $`\nu`$ and the outgoing one at $`\mu`$, and the internal electron carries $`q_{1} = p_{1} + p_{2}`$; in the second the roles of $`\mu`$ and $`\nu`$ are switched, and the internal electron carries $`q_{2} = p_{1} - k_{2}`$ (board at ▶ 31:30)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 31:30](images/notes-lec25-fig2.png)

</details>

$`\alpha_{1}`$ and $`\alpha_{2}`$ are photon polarizations. The photon lines carry a vector index because the polarization carries one; $`\nu`$ always belongs to the incoming photon and $`\mu`$ to the outgoing one. The momentum $`q_{2}`$ of the internal line in the second diagram can be read off the diagram: $`p_{1}`$ comes in and $`k_{2}`$ goes out.

Compared with $`e^{+} e^{-} \to \mu^{+} \mu^{-}`$, this example has two **new elements**, which is why it is a good one to look at:

1. an intermediate **fermionic propagator**;
2. **photons in the external states**.

**25.3.2 The Amplitude**

<sup>[▶ 31:18](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=1878s)</sup>

With the rules we already have, we can write down the amplitude immediately. First the polarization factors of the photons; for the photon in the final state we take the complex conjugate. These two factors are the same for both diagrams, since the external photons are the same. Then we follow the fermion line backwards, starting from the electron in the final state. The order of the factors is important, since they are all matrices in spinor space:

<a id="eq-25.11"></a>

```math
\begin{aligned} i \mathcal{M} = \varepsilon_{\mu}^{( \alpha_{2} ) *} ( k_{2} ) \, \varepsilon_{\nu}^{( \alpha_{1} )} ( p_{2} ) \Big[ & \bar{u}_{s_{1}} ( k_{1} ) ( - i e \gamma^{\mu} ) \frac{- 1}{i {q\!\!\!/}_{1} - m + i \epsilon} ( - i e \gamma^{\nu} ) u_{r_{1}} ( p_{1} ) \\ + \, & \bar{u}_{s_{1}} ( k_{1} ) ( - i e \gamma^{\nu} ) \frac{- 1}{i {q\!\!\!/}_{2} - m + i \epsilon} ( - i e \gamma^{\mu} ) u_{r_{1}} ( p_{1} ) \Big] . \end{aligned} \qquad \text{(25.11)}
```

(The factor $`i`$ in $`i \mathcal{M}`$ is not important.)

> [!NOTE]
> **Note by Claude.** Three places differ from the board. (i) The board has $`\varepsilon_{\nu}^{( \alpha_{1} )} ( k_{1} )`$; the incoming photon has momentum $`p_{2}`$ (Figure 25.2), and $`k_{1}`$ is the outgoing electron. (ii) The board writes the first propagator as $`- 1 / ( i {q\!\!\!/}_{1} - m + i \epsilon )`$ but the second as $`- 1 / ( i {q\!\!\!/}_{2} + m - i \epsilon )`$. Both are written here in the first form, which is the course's fermion propagator, $`1 / ( - i {k\!\!\!/} + m - i \epsilon )`$ ([Lecture 16 Notes](19a-lecture-16-notes.md), (16.32)), and agrees with [(25.13)](#eq-25.13). (iii) The board sums [(25.12)](#eq-25.12) over $`\alpha_{1} , \alpha_{2} , r_{1} , r_{2}`$; the spins of the electron are $`r_{1}`$ (initial) and $`s_{1}`$ (final).

From the questions: the two diagrams are inequivalent, and not because the photon is a vector. Even for scalars they would be two inequivalent diagrams, since the momentum of the internal line is different.

**25.3.3 The Unpolarized Cross Section**

<sup>[▶ 36:12](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=2172s)</sup>

Again we look at the unpolarized cross section: we average over the initial spins and sum over the final ones. Now we also average and sum over the photon polarizations $`\alpha_{1}`$ and $`\alpha_{2}`$. A photon has only two physical polarizations, so averaging over $`\alpha_{1}`$ gives a factor $`\tfrac{1}{2}`$, just as for the electron spin, and we still get

<a id="eq-25.12"></a>

```math
\frac{1}{4} \sum_{\text{spin}} | \mathcal{M} |^{2} = \frac{1}{4} \sum_{\alpha_{1} , \alpha_{2} , r_{1} , s_{1}} | \mathcal{M} |^{2} , \qquad \text{(25.12)}
```

where each index takes the values 1 and 2. We will not do the complete calculation: one squares the amplitude and computes it with the tricks of last time. But a few new tricks are needed, and we explain them.

<a id="s-25-4"></a>

## 25.4 New Tricks for the Calculation

<sup>[▶ 38:45](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=2325s)</sup>

**25.4.1 The Fermion Propagator**

The fermion propagator is the inverse of a matrix. Because of the familiar relation $`( i {k\!\!\!/} + m ) ( i {k\!\!\!/} - m ) = - k^{2} - m^{2}`$, the inverse can be written with the matrix in the numerator:

<a id="eq-25.13"></a>

```math
\frac{- 1}{i {k\!\!\!/} - m + i \epsilon} = \frac{i {k\!\!\!/} + m}{k^{2} + m^{2} - i \epsilon} . \qquad \text{(25.13)}
```

(We need not worry about the $`\epsilon`$, since the denominator is not near zero here.) This simplifies the expression a little.

> [!NOTE]
> **Note by Claude.** On the board the denominator on the left first had $`+ m`$ and was corrected during the lecture ("here should be a minus sign"); its $`i \epsilon`$ term reads $`- i \epsilon`$. It is written here as $`- m + i \epsilon`$, the course's propagator; then $`- ( i {k\!\!\!/} + m ) ( i {k\!\!\!/} - m ) = k^{2} + m^{2}`$ gives the right-hand side, and $`m^{2} \to m^{2} - i \epsilon`$ there corresponds to $`- m \to - m + i \epsilon`$ on the left.

**25.4.2 Sums over Photon Polarizations**

<sup>[▶ 40:20](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=2420s)</sup>

When doing the spin sums, for the spinors we use the same trick as in the last example. For photons there are new elements, and the way to treat them involves some important physics.

Look at one of the external photons; which one does not matter. Take the initial photon. The whole amplitude is a scalar, so it has the structure

<a id="eq-25.14"></a>

```math
i \mathcal{M} = \varepsilon_{\nu}^{( \alpha )} \, M^{\nu} , \qquad \text{(25.14)}
```

where we call the rest $`M^{\nu}`$; its index has to be contracted with the polarization. The sum over polarizations of the square involves

<a id="eq-25.15"></a>

```math
\sum_{\alpha = 1 , 2} \varepsilon_{\mu}^{( \alpha ) *} \varepsilon_{\nu}^{( \alpha )} \, M^{\mu *} M^{\nu} , \qquad \text{(25.15)}
```

and the sum of the polarization vectors is the **transverse projector**, since the physical photon polarizations are projected onto the transverse space:

<a id="eq-25.16"></a>

```math
\sum_{\alpha = 1 , 2} \varepsilon_{\mu}^{( \alpha ) *} \varepsilon_{\nu}^{( \alpha )} = P_{\mu \nu}^{T} . \qquad \text{(25.16)}
```

The transverse projector is a little awkward to work with. **Claim:** we can replace $`\sum_{\alpha = 1 , 2}`$ by $`\sum_{\alpha = 0 , 1 , 2 , 3}`$, the sum over all polarizations, which is much simpler:

<a id="eq-25.17"></a>

```math
\sum_{\text{all } \alpha} \varepsilon_{\mu}^{( \alpha ) *} \varepsilon_{\nu}^{( \alpha )} = \eta_{\mu \nu} . \qquad \text{(25.17)}
```

So the polarization sum can simply be replaced by $`\eta_{\mu \nu}`$. In other words, the claim is that the difference between the two sums, the terms $`\alpha = 0`$ and $`\alpha = 3`$, contributes nothing:

<a id="eq-25.18"></a>

```math
\sum_{\alpha = 0 , 3} \varepsilon_{\mu}^{( \alpha ) *} \varepsilon_{\nu}^{( \alpha )} \, M^{\mu *} M^{\nu} = 0 \quad \Longrightarrow \quad \boxed{ \; | \varepsilon_{\mu}^{( 0 )} M^{\mu} |^{2} = | \varepsilon_{\mu}^{( 3 )} M^{\mu} |^{2} \; } \qquad (\ast\ast) \qquad \text{(25.18)}
```

The two terms cancel each other; they are equal in $`(\ast\ast)`$ because of the signature: the zeroth component comes with a minus sign. This fact turns out to contain very important physics.

> [!NOTE]
> **Note by Claude.** The sum over "all $`\alpha`$" in [(25.17)](#eq-25.17) and [(25.18)](#eq-25.18) is weighted with $`\eta_{\alpha \alpha}`$, as in the completeness relation $`\varepsilon_{\mu}^{( \alpha )} \varepsilon_{\nu}^{( \beta )} \eta_{\alpha \beta} = \eta_{\mu \nu}`$ of [Lecture 21 Notes](24a-lecture-21-notes.md), (21.10): $`- \varepsilon_{\mu}^{( 0 )} \varepsilon_{\nu}^{( 0 )} + \sum_{i = 1}^{3} \varepsilon_{\mu}^{( i )} \varepsilon_{\nu}^{( i )} = \eta_{\mu \nu}`$. The board writes the sums without the weight (and without the star on $`M^{\mu}`$ in [(25.18)](#eq-25.18)); with it, [(25.18)](#eq-25.18) reads $`- | \varepsilon_{\mu}^{( 0 )} M^{\mu} |^{2} + | \varepsilon_{\mu}^{( 3 )} M^{\mu} |^{2} = 0`$, which is $`(\ast\ast)`$.

**25.4.3 The Ward Identity**

<sup>[▶ 48:00](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=2880s)</sup>

Recall our convention for the polarization vectors:

<a id="eq-25.19"></a>

```math
\varepsilon_{\mu}^{( 0 )} = ( 1 , \vec{0} ) , \qquad \varepsilon_{\mu}^{( 3 )} = \left( 0 , \frac{\vec{k}}{| \vec{k} |} \right) , \qquad \text{(25.19)}
```

with $`\varepsilon^{( 3 )}`$ in the direction of $`\vec{k}`$, and $`\varepsilon^{( 1 , 2 )}`$ orthogonal to both.

To see $`(\ast\ast)`$ we can make a general statement, not restricted to this example. Consider a general process with a bunch of initial and final states (on the board, a blob with lines going in and out), one of the initial particles being a photon $`| k , \alpha \rangle`$. Then

<a id="eq-25.20"></a>

```math
i \mathcal{M} = \varepsilon_{\mu}^{( \alpha )} M^{\mu} = \langle \cdots ; + \infty \, | \, \cdots k , \alpha ; - \infty \rangle . \qquad \text{(25.20)}
```

Now recall from the homework (that was the purpose of putting it there: [problem set 11](59-problem-set-11.md), problem 1): the state $`| k , \alpha \rangle`$ with transverse polarization is only a representative in an equivalence class of states. Within the class, states differ by **null states**, whose overlap with any state is zero, so we can shift by a null state and the physics is the same. The shift is like a gauge transformation, and for a null state the polarization is proportional to the momentum:

<a id="eq-25.21"></a>

```math
\varepsilon_{\mu}^{( \alpha )} \to \varepsilon_{\mu}^{( \alpha )} + c ( k ) \, k_{\mu} . \qquad \text{(25.21)}
```

Since the amplitude cannot change under this shift,

<a id="eq-25.22"></a>

```math
M^{\mu} k_{\mu} = 0 . \qquad \text{(25.22)}
```

This very important identity is called the **Ward identity**, and it can simplify calculations a lot. For an on-shell external photon,

<a id="eq-25.23"></a>

```math
k_{\mu} = ( - | \vec{k} | , \vec{k} ) = | \vec{k} | \left( - 1 , \frac{\vec{k}}{| \vec{k} |} \right) = | \vec{k} | \left( - \varepsilon_{\mu}^{( 0 )} + \varepsilon_{\mu}^{( 3 )} \right) , \qquad \text{(25.23)}
```

a fact you also used in the problem set: $`k_{\mu}`$ is the difference of the third and the zeroth polarization vectors. So the Ward identity [(25.22)](#eq-25.22) implies

<a id="eq-25.24"></a>

```math
\varepsilon_{\mu}^{( 0 )} M^{\mu} = \varepsilon_{\mu}^{( 3 )} M^{\mu} \quad \Longrightarrow \quad | \varepsilon_{\mu}^{( 0 )} M^{\mu} |^{2} = | \varepsilon_{\mu}^{( 3 )} M^{\mu} |^{2} , \qquad \text{(25.24)}
```

which is what we wanted to prove. (The overall sign in [(25.23)](#eq-25.23) does not matter much here.) The zeroth and third components together form a null vector, and that does not contribute. This simplifies life a lot.

**25.4.4 Back to Compton Scattering**

<sup>[▶ 56:57](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=3417s)</sup>

The Compton amplitude has two external photons, so we write it as

<a id="eq-25.25"></a>

```math
i \mathcal{M} = \varepsilon_{\mu}^{( \alpha_{2} ) *} \varepsilon_{\nu}^{( \alpha_{1} )} \, T^{\mu \nu} , \qquad \text{(25.25)}
```

calling the rest $`T^{\mu \nu}`$. In the spin sum of $`| \mathcal{M} |^{2}`$ we use the replacement once for each photon:

<a id="eq-25.26"></a>

```math
\sum_{\text{spin}} | \mathcal{M} |^{2} = \sum_{\alpha_{1} , \alpha_{2} = 1 , 2} \varepsilon_{\mu}^{( \alpha_{2} ) *} \varepsilon_{\lambda}^{( \alpha_{2} )} \, \varepsilon_{\nu}^{( \alpha_{1} )} \varepsilon_{\rho}^{( \alpha_{1} ) *} \, T^{\mu \nu} ( T^{\lambda \rho} )^{*} = \eta_{\mu \lambda} \eta_{\nu \rho} \, T^{\mu \nu} ( T^{\lambda \rho} )^{*} . \qquad \text{(25.26)}
```

These are the two important new tricks needed in the Compton case. What remains is the spin sum for the fermions inside $`T^{\mu \nu}`$, done with the same tricks as last time; we will not repeat it.

<a id="s-25-5"></a>

## 25.5 The Result in the Rest Frame of the Electron

<sup>[▶ 59:55](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=3595s)</sup>

For Compton scattering it is often convenient to consider the rest frame of the electron (there is no rest frame for the photon). This is also roughly how the experiment is often done: electrons in matter, without much velocity, and a photon coming in. The incoming photon defines the $`z`$-axis, and it is scattered at an angle $`\theta`$:

<a id="eq-25.27"></a>

```math
p_{1}^{\mu} = ( m , \vec{0} ) , \qquad p_{2}^{\mu} = ( \omega , 0 , 0 , \omega ) , \qquad k_{2}^{\mu} = ( \omega' , \omega' \vec{n} ) , \qquad \text{(25.27)}
```

where $`\vec{n}`$ is the unit vector in the direction of the outgoing photon, at angle $`\theta`$ to the $`z`$-axis. The final momentum $`k_{1}`$ of the electron follows from momentum conservation, and it must satisfy the mass-shell condition:

<a id="eq-25.28"></a>

```math
k_{1} = p_{1} + p_{2} - k_{2} , \qquad k_{1}^{2} = - m^{2} \quad \Longrightarrow \quad ( p_{1} + p_{2} - k_{2} )^{2} = - m^{2} . \qquad \text{(25.28)}
```

From this one can solve for $`\omega'`$ in terms of $`\omega`$ (you can easily check it yourself):

<a id="eq-25.29"></a>

```math
\boxed{ \; \omega' = \frac{\omega}{1 + \frac{\omega}{m} ( 1 - \cos \theta )} \; } \qquad \text{(25.29)}
```

This is the final frequency of the photon, in terms of the initial frequency, the mass of the electron and the scattering angle.

> [!NOTE]
> **Note by Claude.** The step skipped: with $`p_{1}^{2} = - m^{2}`$, $`p_{2}^{2} = k_{2}^{2} = 0`$ and, in the metric $`( - , + , + , + )`$, $`p_{1} \cdot p_{2} = - m \omega`$, $`p_{1} \cdot k_{2} = - m \omega'`$, $`p_{2} \cdot k_{2} = - \omega \omega' ( 1 - \cos \theta )`$, [(25.28)](#eq-25.28) becomes $`- m^{2} - 2 m \omega + 2 m \omega' + 2 \omega \omega' ( 1 - \cos \theta ) = - m^{2}`$, that is $`m ( \omega - \omega' ) = \omega \omega' ( 1 - \cos \theta )`$, which gives [(25.29)](#eq-25.29).

With this setup, the result of the calculation is the differential cross section in the rest frame of the electron. It is symmetric in the azimuthal angle $`\phi`$, so only the dependence on $`\theta`$ is given:

<a id="eq-25.30"></a>

```math
\boxed{ \; \frac{d \sigma}{d \cos \theta} = \frac{\pi \alpha^{2}}{m^{2}} \left( \frac{\omega'}{\omega} \right)^{2} \left( \frac{\omega'}{\omega} + \frac{\omega}{\omega'} - \sin^{2} \theta \right) \; } \qquad \text{(25.30)}
```

where $`\alpha`$ is the fine structure constant and $`\omega'`$ is given by [(25.29)](#eq-25.29). This is the final answer for the Compton cross section.

<a id="s-25-6"></a>

## 25.6 Physical Implications

<sup>[▶ 1:05:51](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=3951s)</sup>

This formula contains a lot of physics.

**25.6.1 Low-Energy Photons: The Thomson Cross Section**

Consider first photons of very low energy, with frequency much smaller than the electron mass, $`\omega \ll m`$ (just shining light on the electrons). Then the second term in the denominator of [(25.29)](#eq-25.29) is approximately zero, and

<a id="eq-25.31"></a>

```math
\omega' \approx \omega : \qquad \text{(25.31)}
```

in this regime the frequency of the photon does not change when it scatters off the electron. With $`\omega' = \omega`$ the first factor of [(25.30)](#eq-25.30) becomes 1, and the bracket becomes $`2 - \sin^{2} \theta = 1 + \cos^{2} \theta`$:

<a id="eq-25.32"></a>

```math
\boxed{ \; \frac{d \sigma}{d \cos \theta} = \frac{\pi \alpha^{2}}{m^{2}} ( 1 + \cos^{2} \theta ) \; } \qquad (1) \qquad \text{(25.32)}
```

This is a famous formula, more than a hundred years old: the **Thomson cross section**, derived from classical electrodynamics and already known in the 19th century.

**25.6.2 The Classical Derivation**

<sup>[▶ 1:08:22](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=4102s)</sup>

Classically, light is an electromagnetic wave, a plane wave with a polarization and an amplitude:

<a id="eq-25.33"></a>

```math
\vec{E} = \vec{\varepsilon}_{0} \, E_{0} \, e^{- i \omega t + i \vec{k} \cdot \vec{x}} . \qquad \text{(25.33)}
```

When light shines on a material, it scatters, and the classical description of the scattering is this. The oscillating electric field makes a charged particle such as the electron oscillate. One can approximate the electron in the matter by a forced harmonic oscillator, and, as you learned in 8.03, under a forced oscillation the acceleration of the electron goes as

<a id="eq-25.34"></a>

```math
\dot{\vec{v}} \propto e^{- i \omega t + i \vec{k} \cdot \vec{x}} . \qquad \text{(25.34)}
```

In classical electrodynamics an accelerated charge emits electromagnetic waves. So the electron radiates, with **frequency $`\omega`$**, the frequency of its driven motion. This is the scattering process from the classical point of view: the wave drives the oscillator, and the oscillator emits. Working it out gives precisely the formula [(25.32)](#eq-25.32).

The classical prediction is very robust: regardless of the value of $`\omega`$,

(a) $`\omega' = \omega`$: the scattering is always **elastic**, the frequency of the light does not change, because the oscillation is driven;

(b) equation (1), [(25.32)](#eq-25.32), holds.

**25.6.3 The Particle Nature of Light**

<sup>[▶ 1:13:38](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=4418s)</sup>

In the early part of the 20th century Compton did this experiment and observed that the frequency can become smaller. In quantum mechanics, according to [(25.29)](#eq-25.29), generically $`\omega' < \omega`$, since the denominator is 1 plus a positive number; the deviation becomes obvious when $`\omega`$ is comparable to $`m`$. In quantum mechanics the scattering is always **inelastic**, and (1) no longer holds.

This makes sense from momentum conservation: when the photon hits the electron, the electron must move, so its energy increases, and the energy of the photon must decrease. In the rest frame the electron always gains energy.

In the early days this could not be explained by classical electrodynamics. It was decisive evidence that light behaves very differently from a classical wave, and the simple fact is explained by treating the photon as a particle. It led to the **particle picture of the photon**.

**25.6.4 High-Energy Photons**

<sup>[▶ 1:16:30](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=4590s)</sup>

If $`\omega \gg m`$, then

<a id="eq-25.35"></a>

```math
\frac{\omega'}{\omega} \approx \frac{m}{\omega} \frac{1}{1 - \cos \theta} \ll 1 , \qquad \text{except near } \theta = 0 . \qquad \text{(25.35)}
```

If the incoming photon has a very high energy, most of the energy goes to the electron, and the final frequency is much smaller than the initial one.

**25.6.5 Inverse Compton Scattering and the Sunyaev–Zeldovich Effect**

<sup>[▶ 1:17:30](https://www.youtube.com/watch?v=I2vEKf7L0Y4&t=4650s)</sup>

All this is in the rest frame of the electron; in a different frame one gets a very different answer. In the rest frame the electron sits still and the photon comes in along $`z`$. Now boost the system in the negative $`z`$ direction, opposite to the photon. As the boost increases, the photon energy becomes smaller and smaller and the electron energy bigger and bigger. In a frame where the photon has a very small energy compared with the electron, a very fast electron hits a very low-energy photon. This is **inverse Compton scattering**: the energy of the electron can be transferred to the photon, which gets a big kick and can come out with very high energy.

This simple effect has important astrophysical applications, among them the **Sunyaev–Zeldovich effect**. The photons of the cosmic microwave background have very low energy, because its temperature is very low. Near a galaxy cluster some of the electrons have very high energy. When they scatter microwave background photons, they give them a big kick, and those photons come out with much higher energy. By looking for such hot spots in the photon spectrum of the sky, one can detect the locations of galaxy clusters. It is a very cool application.

---

[← Lecture 24 Notes](27a-lecture-24-notes.md) · [Contents](00-contents.md) · [Lecture 25: transcript](28-lecture-25-elementary-processes-in-qed-ii.md) · [Lecture 26 Notes →](29a-lecture-26-notes.md)
