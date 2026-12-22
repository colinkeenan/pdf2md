<!-- pdf2md:added -->
[← Lecture 17 Notes](20a-lecture-17-notes.md) · [Contents](00-contents.md) · [Lecture 18: transcript](21-lecture-18-discrete-symmetries.md) · [Lecture 19 Notes →](22a-lecture-19-notes.md)

---

# Lecture 18 Notes

<sup>Lecture 18 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=pRmAa-UyVg8), the text between them is rewritten from the [transcript](21-lecture-18-discrete-symmetries.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-18-apr-12-2023"></a>Lecture 18 (Apr. 12, 2023)

_Discrete symmetries: parity, time reversal and charge conjugation; anti-linear and anti-unitary operators; the discrete symmetries of a complex scalar field and of the Dirac field; path integrals for fermions: Grassmann variables, their functions, derivatives and integrals._

<a id="s-18-1"></a>

## 18.1 Recap: Discrete Symmetries

<sup>[▶ 0:10](https://www.youtube.com/watch?v=pRmAa-UyVg8&t=10s)</sup>

Last time we started talking about discrete symmetries. Take the complex scalar theory

<a id="eq-18.1"></a>

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi^{*} \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{*} \phi - \frac{\lambda}{4 !} ( \phi^{*} \phi )^{2} . \qquad \text{(18.1)}
```

> [!NOTE]
> **Note by Claude.** [(18.1)](#eq-18.1) is as on the board. Elsewhere in the course the complex scalar field is normalized without the factors $`\tfrac{1}{2}`$: $`\mathcal{L} = - \partial_{\mu} \phi \, \partial^{\mu} \phi^{*} - m^{2} \phi^{*} \phi`$ in [(5.19)](08a-lecture-5-notes.md#eq-5.19), with the interaction $`- \tfrac{\lambda}{4} ( \phi^{*} \phi )^{2}`$ in [problem set 7](51-problem-set-7.md), equation (8). That is the normalization that goes with the mode expansion [(18.15)](#eq-18.15) below. For the symmetries discussed here the coefficients play no role.

In addition to the $`U ( 1 )`$ symmetry, classically this theory also has discrete symmetries. The first is **parity**, which we normally denote by the symbol $`\mathcal{P}`$. It acts on $`x^{\mu}`$ by flipping all the spatial directions. The second is **time reversal**, written as a script $`\mathcal{T}`$, which flips the time and does not do anything to $`\vec{x}`$:

<a id="eq-18.2"></a>

```math
\mathcal{P} x^{\mu} = ( t , - \vec{x} ) , \qquad \mathcal{T} x^{\mu} = ( - t , \vec{x} ) . \qquad \text{(18.2)}
```

The third is **charge conjugation**, which takes $`\phi`$ to $`\phi^{*}`$:

<a id="eq-18.3"></a>

```math
\phi \leftrightarrow \phi^{*} . \qquad \text{(18.3)}
```

Our goal is to understand these symmetries at the quantum level.

<a id="s-18-2"></a>

## 18.2 Time Reversal in Quantum Mechanics

<sup>[▶ 1:47](https://www.youtube.com/watch?v=pRmAa-UyVg8&t=107s)</sup>

In quantum mechanics, symmetry transformations correspond to unitary transformations. We have already seen this for continuous symmetries, and the same is true of discrete symmetries: they, too, are implemented by some unitary operator. There is a slight subtlety with time reversal. All the other symmetry transformations correspond to unitary transformations; time reversal corresponds to an **anti-unitary** transformation. Let us review where this comes from. For the moment we talk just about quantum mechanics, and do not worry about field theory.

Denote by $`U_{T}`$ the operator for time reversal. The claim is that $`U_{T}`$ should be **anti-linear**, and that it is not an ordinary unitary operator but an anti-unitary one.

Suppose we have a system that is time-reversal invariant. By definition of a symmetry, this means that the operator of the transformation commutes with the Hamiltonian,

<a id="eq-18.4"></a>

```math
[ U_{T} , H ] = 0 . \qquad \text{(18.4)}
```

Let $`U_{T}`$ act on a wave function,

<a id="eq-18.5"></a>

```math
U_{T} \, \psi ( x ) = \psi' ( x ) . \qquad \text{(18.5)}
```

Physically, by time reversal we expect the following: if $`\psi`$ satisfies the standard Schrödinger equation,

<a id="eq-18.6"></a>

```math
i \partial_{t} \psi = H \psi , \qquad \text{(18.6)}
```

then $`\psi'`$ should satisfy the same Schrödinger equation with $`t \to - t`$. Taking $`t`$ to $`- t`$ gives an additional minus sign, so $`\psi'`$ should satisfy

<a id="eq-18.7"></a>

```math
- i \partial_{t} \psi' ( x ) = H \psi' . \qquad \text{(18.7)}
```

This is what we mean by time reversal. Now let us see how to get [(18.7)](#eq-18.7) from [(18.6)](#eq-18.6) by using [(18.4)](#eq-18.4). We act with $`U_{T}`$ from the left on [(18.6)](#eq-18.6). On the right-hand side $`U_{T}`$ commutes with $`H`$, so $`U_{T} H \psi = H U_{T} \psi = H \psi'`$, and we have

<a id="eq-18.8"></a>

```math
U_{T} \, i \partial_{t} \psi = H \psi' . \qquad \text{(18.8)}
```

In the ordinary situation we would now be in trouble. $`U_{T}`$ is an operator, $`i`$ is a c-number and $`\partial_{t}`$ is just a derivative, so $`U_{T}`$ would pass directly through $`i`$ and $`\partial_{t}`$ and act on $`\psi`$; we would then get the same equation for $`\psi'`$ rather than the equation with a minus sign. The only way to get [(18.7)](#eq-18.7) is to require that when $`U_{T}`$ passes through $`i`$, it takes it to $`- i`$:

<a id="eq-18.9"></a>

```math
U_{T} \, i = - i \, U_{T} . \qquad \text{(18.9)}
```

This leads to the definition of an **anti-linear operator**: an operator $`A`$ is anti-linear if, when it passes through a number $`c`$ (just an ordinary c-number), the number becomes its complex conjugate,

<a id="eq-18.10"></a>

```math
A \, c = c^{*} A . \qquad \text{(18.10)}
```

So in order to be a time-reversal operator, $`U_{T}`$ has to be anti-linear, since $`- i`$ is the complex conjugate of $`i`$.

Because an anti-linear operator has this weird property, the definition of its adjoint must also be changed. For an ordinary operator $`A`$ the standard definition of the adjoint is $`\langle \psi | A^{\dagger} \chi \rangle = \langle A \psi | \chi \rangle`$. For an anti-linear $`A`$ we put an additional star:

<a id="eq-18.11"></a>

```math
\langle \psi | A^{\dagger} \chi \rangle = \langle A \psi | \chi \rangle^{*} . \qquad \text{(18.11)}
```

The reason for the star is precisely the property [(18.10)](#eq-18.10). If we put a c-number in front of a state, we should be able to take it outside the overlap; for this to be compatible with the property of an anti-linear operator, the adjoint has to be defined in this way, so that the story is consistent. It is left as an exercise to show that this is the right definition.

Similarly, the standard condition for $`U`$ to be unitary is $`\langle U \psi | U \chi \rangle = \langle \psi | \chi \rangle`$. For an **anti-unitary** operator we again just put the star:

<a id="eq-18.12"></a>

```math
\langle U \psi | U \chi \rangle = \langle \psi | \chi \rangle^{*} . \qquad \text{(18.12)}
```

The claim is that the time-reversal operator $`U_{T}`$ should be an anti-unitary operator in order to be a symmetry. This ends the brief review of time reversal in quantum mechanics.

From the questions:

- The equation [(18.7)](#eq-18.7) is not derived: it is the definition of time reversal, what we physically mean by it. Whatever implements time reversal has to achieve [(18.7)](#eq-18.7). What we derive is that, in order to achieve it, $`U_{T}`$ has to be anti-linear.
- Instead of making $`U_{T}`$ anti-linear, could one say that $`U_{T}`$ and $`H`$ anticommute? For this particular equation that can work, but it does not work as well: one would go against the principle that $`H`$ commutes with a symmetry, which is considered the more sacred principle. It is much easier to make $`U_{T}`$ anti-linear.

<a id="s-18-3"></a>

## 18.3 Discrete Symmetries of a Complex Scalar Field

<sup>[▶ 15:00](https://www.youtube.com/watch?v=pRmAa-UyVg8&t=900s)</sup>

Now we look at the quantum version of these symmetries in quantum field theory. Before the Dirac theory, we warm up with the complex scalar field, which is much simpler.

The action of [(18.1)](#eq-18.1) is invariant under all three transformations. If we flip the spatial directions, clearly the Lagrangian is invariant. If we flip the time direction, it is also invariant, because the time derivative appears quadratically. And if we change $`\phi`$ to $`\phi^{*}`$, the Lagrangian is again invariant. Quantum mechanically, these symmetries should be implemented by some unitary operators $`U_{P}`$, $`U_{T}`$ and $`U_{C}`$: in each case the transformation of the field is generated by the action of the operator,

<a id="eq-18.13"></a>

```math
\begin{aligned} \text{parity:} \quad \phi ( x ) &\to \phi' ( x ) = \eta_{P} \, \phi ( \mathcal{P} x ) = U_{P} \, \phi ( x ) \, U_{P}^{\dagger} , \\ \mathcal{T} : \quad \phi ( x ) &\to \phi' ( x ) = \eta_{T} \, \phi ( \mathcal{T} x ) = U_{T} \, \phi ( x ) \, U_{T}^{\dagger} , \\ \mathcal{C} : \quad \phi ( x ) &\to \phi' ( x ) = \eta_{C} \, \phi^{*} ( x ) = U_{C} \, \phi ( x ) \, U_{C}^{\dagger} . \end{aligned} \qquad \text{(18.13)}
```

Here $`\eta_{P}`$, $`\eta_{T}`$ and $`\eta_{C}`$ are phases. Just flipping the argument is certainly a symmetry of the Lagrangian; but in principle one can also put an arbitrary phase in front, because the Lagrangian depends only on the combination of $`\phi`$ with $`\phi^{\dagger}`$, so with the phase it is still invariant.

**Can these phases be arbitrary?** For the complex scalar they should not be. Take parity as the example. If we do parity twice, we should go back to the original system: after two reflections nothing has changed at all. So when we apply the transformation twice, $`\phi`$ should come back to itself. Indeed $`\mathcal{P}^{2} x = x`$; but then the phase should also come back to itself, which means

<a id="eq-18.14"></a>

```math
\eta_{P}^{2} = 1 \quad \Longrightarrow \quad \eta_{P} = \pm 1 . \qquad \text{(18.14)}
```

So $`\eta_{P}`$ can only be $`\pm 1`$; but it can be $`- 1`$, it does not have to be $`+ 1`$. When $`\eta_{P} = 1`$, we call $`\phi`$ a **scalar**; when $`\eta_{P} = - 1`$, we call it a **pseudoscalar**. Similar things can be said about $`\eta_{T}`$ and $`\eta_{C}`$.

**Action on the creation and annihilation operators.** Recall that $`\phi`$ is expressed in terms of creation and annihilation operators,

<a id="eq-18.15"></a>

```math
\phi ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left( a_{\vec{k}} \, e^{i k \cdot x} + b_{\vec{k}}^{\dagger} \, e^{- i k \cdot x} \right) . \qquad \text{(18.15)}
```

By requiring

<a id="eq-18.16"></a>

```math
U_{P} \, \phi ( x ) \, U_{P}^{\dagger} = \eta_{P} \, \phi ( \mathcal{P} x ) , \qquad \text{(18.16)}
```

we can work out how $`U_{P}`$ acts on $`a`$ and $`b`$, and in the same way for $`U_{T}`$. One finds

<a id="eq-18.17"></a>

```math
U_{P} \, a_{\vec{k}} \, U_{P}^{\dagger} = \eta_{P} \, a_{- \vec{k}} , \qquad U_{T} \, a_{\vec{k}} \, U_{T}^{\dagger} = \eta_{T} \, a_{- \vec{k}} , \qquad \text{(18.17)}
```

and similarly with $`b_{\vec{k}}`$. This makes complete sense, because we interpret $`\vec{k}`$ as the momentum: under a reflection of the spatial directions the momentum also changes direction, so parity takes $`a_{\vec{k}}`$ to $`a_{- \vec{k}}`$; and when the direction of time is reversed, the momentum also changes sign.

Charge conjugation is a little more interesting:

<a id="eq-18.18"></a>

```math
U_{C} \, a_{\vec{k}} \, U_{C}^{\dagger} = \eta_{C} \, b_{\vec{k}} , \qquad \text{(18.18)}
```

and similarly it takes $`b_{\vec{k}}`$ to $`a_{\vec{k}}`$. What charge conjugation does is to **exchange particle and antiparticle**.

> [!NOTE]
> **Note by Claude.** The lecture gives these results without the steps. In [(18.15)](#eq-18.15), $`k \cdot x = - \omega_{\vec{k}} t + \vec{k} \cdot \vec{x}`$. In $`\phi ( \mathcal{P} x )`$ the sign of $`\vec{k} \cdot \vec{x}`$ is reversed; renaming $`\vec{k} \to - \vec{k}`$ under the integral, the coefficient of $`e^{i k \cdot x}`$ is $`a_{- \vec{k}}`$, which gives the first equation of [(18.17)](#eq-18.17). For time reversal the anti-linearity of $`U_{T}`$ matters: $`U_{T} \, a_{\vec{k}} \, e^{i k \cdot x} \, U_{T}^{\dagger} = ( U_{T} \, a_{\vec{k}} \, U_{T}^{\dagger} ) \, e^{- i k \cdot x}`$ by [(18.10)](#eq-18.10), and $`e^{- i k \cdot x} = e^{i \omega_{\vec{k}} t - i \vec{k} \cdot \vec{x}}`$ is the exponential that multiplies $`a_{- \vec{k}}`$ in $`\phi ( \mathcal{T} x )`$. For charge conjugation, the operator that stands for $`\phi^{*}`$ is $`\phi^{\dagger}`$, in which $`b_{\vec{k}}`$ multiplies $`e^{i k \cdot x}`$.

From the questions:

- The three phases are independent. If $`\eta_{P} = 1`$, then $`\eta_{T}`$ and $`\eta_{C}`$ do not have to be $`1`$ as well; $`\eta_{T}`$ can be $`- 1`$, for example.
- In what sense is $`\phi`$ "a scalar" when $`\eta_{P} = 1`$? It is a convention, a name, to distinguish the two cases: the ordinary scalar and the pseudoscalar. With three signs there are eight possibilities, and one could invent eight names; people normally do not bother, and for the other cases one just specifies whether the phase is $`1`$ or $`- 1`$. Parity is the one that is often used, and the reason for giving it names is the pions: pions are pseudoscalars, they transform under parity with a minus sign. The Higgs would be an ordinary scalar, which transforms with $`+ 1`$.

<a id="s-18-4"></a>

## 18.4 Discrete Symmetries of the Dirac Field

<sup>[▶ 26:13](https://www.youtube.com/watch?v=pRmAa-UyVg8&t=1573s)</sup>

With the story of the scalar field in hand we can look at the Dirac field, which is more intricate. Its action and its equation of motion are

<a id="eq-18.19"></a>

```math
S = - i \int d^{4} x \; \bar{\psi} \, ( \gamma^{\mu} \partial_{\mu} - m ) \, \psi , \qquad \text{(18.19)}
```

<a id="eq-18.20"></a>

```math
( \gamma^{\mu} \partial_{\mu} - m ) \, \psi = 0 . \qquad \text{(18.20)}
```

<a id="s-18-4-1"></a>

**18.4.1 Parity**

<sup>[▶ 27:15](https://www.youtube.com/watch?v=pRmAa-UyVg8&t=1635s)</sup>

With the Dirac field everything becomes tricky. If we naively generalize the scalar story, we would say that under parity the Dirac field transforms as

<a id="eq-18.21"></a>

```math
\psi ( x ) \to \psi' ( x ) = \eta_{P} \, \psi ( \mathcal{P} x ) , \qquad \text{(18.21)}
```

maybe with some phase. But $`\psi`$ now has four components, and nobody tells us that under parity the different components cannot get reshuffled. Under Lorentz transformations they do get reshuffled: for a spinor, a Lorentz transformation acts not only on $`x`$ but also on the internal space of the spinor. We should expect the most general parity transformation to act on the internal space as well. So a phase is not enough; we have to put a matrix there, which we call $`D`$, and whatever phase there is will be absorbed in $`D`$:

<a id="eq-18.22"></a>

```math
\psi ( x ) \to \psi' ( x ) = D \, \psi ( \mathcal{P} x ) . \qquad \text{(18.22)}
```

For notational convenience we also write this as

<a id="eq-18.23"></a>

```math
\psi' ( x' ) = D \, \psi ( x ) , \qquad x' = \mathcal{P} x . \qquad \text{(18.23)}
```

These two are the same equation. $`D`$ is a matrix acting on the spinor space.

**In what sense is the Dirac theory parity invariant?** We formulate it in terms of the equation of motion; one can equivalently formulate it in terms of the action. That the Dirac equation has a parity symmetry means: given a $`\psi`$ that satisfies the Dirac equation [(18.20)](#eq-18.20), there exists a $`D`$ so that the transformed $`\psi'`$ still satisfies the Dirac equation, but in the reflected space,

<a id="eq-18.24"></a>

```math
( \gamma^{\mu} \partial_{\mu}' - m ) \, \psi' ( x' ) = 0 . \qquad \text{(18.24)}
```

That the theory has a parity symmetry means that in the reflected space we have the same form of the equation. This is the same concept as the Lorentz covariance that we described earlier.

We want to find a $`D`$ so that this is satisfied. Write [(18.24)](#eq-18.24) more explicitly. $`\partial_{0}'`$ is the same as the original $`\partial_{0}`$, since the time direction is not flipped; the spatial directions are flipped, so $`\partial_{i}' = - \partial_{i}`$. Removing the primes and using [(18.23)](#eq-18.23) for $`\psi' ( x' )`$, [(18.24)](#eq-18.24) becomes

<a id="eq-18.25"></a>

```math
( \gamma^{0} \partial_{0} - \gamma^{i} \partial_{i} - m ) \, D \, \psi ( x ) = 0 . \qquad \text{(18.25)}
```

Compare this with the original equation [(18.20)](#eq-18.20), multiplied by $`D`$ from the left:

<a id="eq-18.26"></a>

```math
D \, ( \gamma^{0} \partial_{0} + \gamma^{i} \partial_{i} - m ) \, \psi ( x ) = 0 . \qquad \text{(18.26)}
```

Given [(18.26)](#eq-18.26) we should have [(18.25)](#eq-18.25): we want these two equations to be equivalent. The last term is the same in both, because $`m`$ is just a number, which commutes with $`D`$. For the other terms to agree, $`D`$ should commute with $`\gamma^{0}`$ but anticommute with $`\gamma^{i}`$, so that the sign changes when $`D`$ is brought to the other side of $`\gamma^{i}`$. One can immediately write down such a matrix: it has to be proportional to $`\gamma^{0}`$, and we can put a phase in front,

<a id="eq-18.27"></a>

```math
D = \eta_{P} \, \gamma^{0} . \qquad \text{(18.27)}
```

This is how $`\psi`$ transforms under parity.

One can further constrain $`\eta_{P}`$, but here the story is a little subtle. Recall from quantum mechanics that a spin-$`\tfrac{1}{2}`$ particle rotated by 360 degrees does not have to go back to itself; it can come back with a minus sign. There is an intricate story about which $`\eta_{P}`$ are allowed, and we will not go into it; but the basic idea is the one above.

From the questions:

- Why does parity not transform the gamma matrices, when it changes $`\partial_{\mu}`$? The gamma matrices are just some numbers. They are not spacetime variables, so they do not change under parity.
- Why a matrix, that is, why should the transformation be linear in $`\psi`$ and not some complicated function of $`\psi`$? $`D`$ does not have to be a non-trivial matrix (it could be the identity); we look for a $`D`$ that makes [(18.24)](#eq-18.24) true. A matrix is the simplest possibility, and one does the simplest thing first: if it can be made to work, nothing more is needed. Also, physically we expect parity to be a linear operation. If we add two things together and then do the parity transformation, the result should still be the sum; a non-linear function would not satisfy that property.
- Could the two equations [(18.25)](#eq-18.25) and [(18.26)](#eq-18.26) be made equivalent in another way, with $`\gamma^{0}`$ real and the $`\gamma^{i}`$ purely imaginary? No. The equations should hold for any $`\gamma^{0}`$ and any $`\gamma^{i}`$: parity should work in any representation of the gamma matrices.

<a id="s-18-4-2"></a>

**18.4.2 Charge Conjugation**

<sup>[▶ 38:36](https://www.youtube.com/watch?v=pRmAa-UyVg8&t=2316s)</sup>

The idea for charge conjugation and time reversal of fermions is completely similar, so we go a little faster: we outline the same idea and write down the results.

For the scalar, charge conjugation just takes $`\phi`$ to $`\phi^{*}`$. For the Dirac field, $`\psi'`$ should again be proportional to $`\psi^{*}`$. A simple way to construct $`\psi^{*}`$ is to take $`\bar{\psi}`$ and then the transpose: $`\bar{\psi}^{T}`$ is some linear combination of the components of $`\psi^{*}`$. From what we discussed for parity, we should also allow a matrix:

<a id="eq-18.28"></a>

```math
\psi' ( x ) = C \, \bar{\psi}^{T} . \qquad \text{(18.28)}
```

$`C`$ is again a matrix in the spinor space. The statement of charge conjugation symmetry is that there exists a $`C`$ such that, given [(18.20)](#eq-18.20), $`\psi'`$ satisfies the same equation:

<a id="eq-18.29"></a>

```math
( \gamma^{\mu} \partial_{\mu} - m ) \, \psi' ( x ) = 0 . \qquad \text{(18.29)}
```

Since $`\psi'`$ is related to $`\psi`$ by taking the bar and the transpose, we first do the bar operation on [(18.20)](#eq-18.20) and then the transpose. The bar operation gives (you can easily check it yourself)

<a id="eq-18.30"></a>

```math
\bar{\psi} \, ( \gamma^{\mu} \overleftarrow{\partial}_{\mu} + m ) = 0 . \qquad \text{(18.30)}
```

Now we take the transpose. This gives $`( \gamma^{\mu T} \partial_{\mu} + m ) \, \bar{\psi}^{T} = 0`$, and by the definition [(18.28)](#eq-18.28), $`\bar{\psi}^{T} = C^{- 1} \psi' ( x )`$:

<a id="eq-18.31"></a>

```math
( \gamma^{\mu T} \partial_{\mu} + m ) \, C^{- 1} \, \psi' ( x ) = 0 . \qquad \text{(18.31)}
```

We want this equation to be equivalent to [(18.29)](#eq-18.29). The idea is the same as before: acting with $`C`$ from the left on [(18.31)](#eq-18.31) and comparing, we conclude that $`\gamma^{\mu T}`$ should be related to $`\gamma^{\mu}`$ through the matrix $`C`$, with a minus sign:

<a id="eq-18.32"></a>

```math
\gamma^{\mu T} = - C^{- 1} \, \gamma^{\mu} \, C . \qquad \text{(18.32)}
```

If we can find a $`C`$ that satisfies this equation, then the two equations are equivalent.

**Does such a matrix $`C`$ exist?** It always exists, for the following reason. One can check that, given that the $`\gamma^{\mu}`$ satisfy the Clifford algebra, the matrices $`- \gamma^{\mu T}`$ satisfy the same algebra:

<a id="eq-18.33"></a>

```math
\{ \gamma^{\mu} , \gamma^{\nu} \} = 2 \eta^{\mu \nu} \quad \Longrightarrow \quad \{ - \gamma^{\mu T} , - \gamma^{\nu T} \} = 2 \eta^{\mu \nu} . \qquad \text{(18.33)}
```

So the $`- \gamma^{\mu T}`$ are another allowed set of gamma matrices. As we discussed before, one can prove mathematically that all representations of the gamma matrices are equivalent. That means that there must exist some matrix which relates the two sets: **$`C`$ must exist.**

It is not so easy to write down $`C`$ explicitly. For parity we could write the expression [(18.27)](#eq-18.27) for $`D`$ regardless of the choice of gamma matrices; here that is not the case. Of course, for a specific choice of representation of the gamma matrices one can write down $`C`$. But it is enough for us to know that $`C`$ exists. Under charge conjugation $`\psi`$ transforms as in [(18.28)](#eq-18.28), with $`C`$ satisfying the condition [(18.32)](#eq-18.32).

<a id="s-18-4-3"></a>

**18.4.3 Time Reversal**

<sup>[▶ 45:40](https://www.youtube.com/watch?v=pRmAa-UyVg8&t=2740s)</sup>

The idea is again similar. Now we use $`U_{T}`$. Suppose that $`\psi'`$ is again given by some matrix $`D_{T}`$ acting on $`\psi ( \mathcal{T} x )`$, in direct analogy with the transformation [(18.13)](#eq-18.13) of the scalar:

<a id="eq-18.34"></a>

```math
\psi' ( x ) = D_{T} \, \psi ( \mathcal{T} x ) , \qquad \text{or} \qquad \psi' ( x' ) = D_{T} \, \psi ( x ) , \quad x' = \mathcal{T} x . \qquad \text{(18.34)}
```

We just flip the time direction. The statement of time-reversal symmetry is again that, given [(18.20)](#eq-18.20), the transformed field satisfies the equation in the new frame,

<a id="eq-18.35"></a>

```math
( \gamma^{\mu} \partial_{\mu}' - m ) \, \psi' ( x' ) = 0 . \qquad \text{(18.35)}
```

The story is then similar: one starts from the original equation and tries to match the two equations. We do not go into the details. In the end one finds that $`D_{T}`$ should satisfy

<a id="eq-18.36"></a>

```math
( \gamma^{\mu} )^{T} = D_{T}^{T} \, \gamma^{\mu} \, D_{T}^{- 1 \, T} . \qquad \text{(18.36)}
```

Now compare this with [(18.32)](#eq-18.32): the two equations differ just by a minus sign. So we can satisfy [(18.36)](#eq-18.36) by taking

<a id="eq-18.37"></a>

```math
D_{T}^{T} = C^{- 1} \gamma^{5} . \qquad \text{(18.37)}
```

When $`\gamma^{5}`$ is commuted through $`\gamma^{\mu}`$ it generates a minus sign, and that accounts for the extra minus sign. So if we know $`C`$, we also know the matrix of the time-reversal symmetry.

> [!NOTE]
> **Note by Claude.** The lecture skips the steps to [(18.36)](#eq-18.36). The transposes there come from the anti-linearity of $`U_{T}`$, which [(18.35)](#eq-18.35) as written does not show. In the quantum theory $`\psi' ( x ) = U_{T} \, \psi ( x ) \, U_{T}^{\dagger}`$, and $`U_{T}`$ turns every number it passes into its complex conjugate ([(18.10)](#eq-18.10)), also the entries of the gamma matrices. Acting with $`U_{T}`$ on [(18.20)](#eq-18.20) therefore gives $`( \gamma^{\mu *} \partial_{\mu}' - m ) \, \psi' ( x' ) = 0`$, with $`\gamma^{\mu *}`$ in the place of the $`\gamma^{\mu}`$ of [(18.35)](#eq-18.35). Now $`\gamma^{0 *} = - \gamma^{0 T}`$ and $`\gamma^{i *} = \gamma^{i T}`$, because $`\gamma^{0}`$ is anti-Hermitian and the $`\gamma^{i}`$ are Hermitian ([(14.3)](17a-lecture-14-notes.md#eq-14.3)), and $`\partial_{0}' = - \partial_{0}`$, $`\partial_{i}' = \partial_{i}`$. With [(18.34)](#eq-18.34) the equation becomes $`( \gamma^{\mu T} \partial_{\mu} - m ) \, D_{T} \, \psi ( x ) = 0`$, which follows from [(18.20)](#eq-18.20) if $`\gamma^{\mu T} D_{T} = D_{T} \gamma^{\mu}`$; the transpose of this relation is [(18.36)](#eq-18.36). (Without the complex conjugation one would find instead a $`D_{T}`$ that anticommutes with $`\gamma^{0}`$ and commutes with the $`\gamma^{i}`$.) That [(18.37)](#eq-18.37) solves [(18.36)](#eq-18.36): $`D_{T}^{T} \gamma^{\mu} D_{T}^{- 1 \, T} = C^{- 1} \gamma^{5} \gamma^{\mu} ( \gamma^{5} )^{- 1} C = - C^{- 1} \gamma^{\mu} C = \gamma^{\mu T}`$, by $`\{ \gamma^{5} , \gamma^{\mu} \} = 0`$ ([problem set 9](55-problem-set-9.md)) and [(18.32)](#eq-18.32).

From the questions:

- Only the operator $`U_{T}`$ itself is anti-linear. $`D_{T}`$ is a specific matrix acting on the spinor space, made up from the gamma matrices: it is just an ordinary matrix of numbers.
- Parity is a reflection in space and time reversal a reflection in time; can a Lorentz boost relate the two? No. They are independent discrete transformations, not related by a boost or by any other continuous transformation. If they were related by a boost, which we already understand, we would only need to worry about one of them.
- There is only one independent parity transformation, in any number of dimensions.
- Can a quantity be conserved in one frame but not in a Lorentz-boosted frame? No: if it is conserved in one frame, it is conserved in all of them. The conservation equation $`\partial_{\mu} J^{\mu} = 0`$ is a covariant equation, which has the same form in any frame. The charge itself is different in different frames (they are related by the transformation), but in any frame one can define a conserved charge.

<a id="s-18-5"></a>

## 18.5 Path Integrals for Fermions

<sup>[▶ 52:50](https://www.youtube.com/watch?v=pRmAa-UyVg8&t=3170s)</sup>

We move on to the next topic: finally, path integrals for fermions. With path integrals we can do interactions. Remember that once we knew how to do path integrals for scalars, we could easily treat interactions; the path integral for fermions will likewise give us a very simple way to treat interacting theories.

Recall the path integrals we considered before. In ordinary quantum mechanics we have the commutator of $`\hat{x}`$ and $`\hat{p}`$, and in the path integral we integrate over all configurations of $`x ( t )`$:

<a id="eq-18.38"></a>

```math
\text{QM:} \qquad [ \hat{x} , \hat{p} ] = i , \qquad \int D x ( t ) \cdots . \qquad \text{(18.38)}
```

Here $`x ( t )`$ is just an ordinary function; we integrate over all possible trajectories. In quantum field theory we have the field operator (written with a hat to emphasize that it is an operator) and its conjugate momentum, whose commutator is $`i`$ times a delta function, and in the path integral we integrate over all configurations of $`\phi ( t , \vec{x} )`$:

<a id="eq-18.39"></a>

```math
\text{QFT:} \qquad [ \hat{\phi} ( t , \vec{x} ) , \pi ( t , \vec{x}' ) ] = i \cdots , \qquad \int D \phi ( t , \vec{x} ) . \qquad \text{(18.39)}
```

Now $`\phi ( t , \vec{x} )`$ is just a classical field: essentially we view it as an ordinary function, and we integrate over all possible functions.

Now we have to do fermions. Here $`\psi`$ is a little weird, because, as we discussed before, we no longer have a commutator; we have an anticommutator,

<a id="eq-18.40"></a>

```math
\text{Dirac:} \qquad \{ \psi , \pi_{\psi} \} = i \cdots . \qquad \text{(18.40)}
```

So what do we do? Do we still follow the same rule, or do we have to change the rule?

Feynman came up with the idea of the path integral in 1948. The generalization to scalar fields is immediate. He then wanted to generalize it to fermions, but for a long time he could not do it: if one just uses the method above for fermions, it does not work (we will not go through that exercise). For many years he could not find the answer. Then in the early 1960s (1962 or 1965), some fifteen years after the discovery of the path integral, the Soviet physicist Berezin came up with a brilliant idea that solved the problem.

The basic idea is this. Berezin postulated that what appears in the path integral is an analog of the classical version of the operator $`\psi`$. What would be the classical version of an anticommutator? It should just be quantities that anticommute. So "classically" (in quotes, because we only do this in the path integral) the Dirac field corresponds to **anticommuting objects**. In the path integral we then just integrate over $`\psi`$, where $`\psi`$ is an anticommuting object.

It turns out that this brilliantly solves the problem. It immediately works, and in hindsight it is extremely simple; but Feynman could not figure it out himself.

<a id="s-18-6"></a>

## 18.6 Grassmann Variables

<sup>[▶ 58:50](https://www.youtube.com/watch?v=pRmAa-UyVg8&t=3530s)</sup>

Let us talk a little about these anticommuting objects. They are called **Grassmann variables**, or Grassmann numbers.

<a id="s-18-6-1"></a>

**18.6.1 Functions and Derivatives**

Grassmann objects just anticommute. They even anticommute with themselves; and if an object $`\theta`$ anticommutes with itself, then $`\theta^{2}`$ equals $`- \theta^{2}`$ and can only be zero. For two such objects $`\theta`$ and $`\eta`$,

<a id="eq-18.41"></a>

```math
\theta^{2} = 0 , \qquad \theta \eta = - \eta \theta , \qquad \eta^{2} = 0 . \qquad \text{(18.41)}
```

This property makes these objects very simple.

We can also talk about functions of such objects. We define a function $`f ( \theta )`$ by its power series, as we would for a Gaussian or whatever function. To zeroth order there is $`f_{0}`$, the value at $`\theta = 0`$, and then the term $`f_{1} \theta`$. The next term would have $`\theta^{2}`$, which is zero, and so are all the higher-order terms. So there are only two terms:

<a id="eq-18.42"></a>

```math
f ( \theta ) = f_{0} + f_{1} \theta . \qquad \text{(18.42)}
```

Any function of this variable has just the constant term and the term proportional to $`\theta`$. With two variables $`\theta_{1}`$ and $`\theta_{2}`$, we expand in the same way and find

<a id="eq-18.43"></a>

```math
f ( \theta_{1} , \theta_{2} ) = f_{0} + f_{1} \theta_{1} + f_{2} \theta_{2} + f_{12} \, \theta_{1} \theta_{2} . \qquad \text{(18.43)}
```

That is it: any other term would involve either $`\theta_{1}^{2}`$ or $`\theta_{2}^{2}`$, which is zero.

Differentiation is extremely simple. Since $`f_{0}`$ is a constant,

<a id="eq-18.44"></a>

```math
\frac{d f ( \theta )}{d \theta} = f_{1} . \qquad \text{(18.44)}
```

One has to be careful with a function of several variables: there it matters whether the derivative is taken from the left or from the right. Take the derivative with respect to $`\theta_{1}`$ of [(18.43)](#eq-18.43) from the left. The first term gives zero, the second gives $`f_{1}`$, the third does not depend on $`\theta_{1}`$ and gives zero, and in the last term we just remove $`\theta_{1}`$:

<a id="eq-18.45"></a>

```math
\frac{\partial}{\partial \theta_{1}} f ( \theta_{1} , \theta_{2} ) = f_{1} + f_{12} \, \theta_{2} . \qquad \text{(18.45)}
```

Now take the derivative from the right, which we denote by an arrow pointing to the left. For the term $`f_{1} \theta_{1}`$ it does not matter, since there is only $`\theta_{1}`$, and we get $`f_{1}`$ again. But in the last term there is a $`\theta_{2}`$ to the right of $`\theta_{1}`$; we first have to move $`\theta_{1}`$ to the right of $`\theta_{2}`$, and that gives a minus sign:

<a id="eq-18.46"></a>

```math
f ( \theta_{1} , \theta_{2} ) \frac{\overleftarrow{\partial}}{\partial \theta_{1}} = f_{1} - f_{12} \, \theta_{2} . \qquad \text{(18.46)}
```

The two differ by a minus sign. **From now on, unless it is specifically mentioned, we always take the derivative from the left.**

As examples of functions,

<a id="eq-18.47"></a>

```math
f ( \theta ) = e^{\theta} = 1 + \theta , \qquad \frac{1}{1 + \theta} = 1 - \theta . \qquad \text{(18.47)}
```

Functions of these variables are very simple.

From the questions: the coefficients $`f_{0}`$, $`f_{1}`$ are just some numbers; they can be complex or real. They come from the Taylor expansion of whatever function one is looking at, as in [(18.47)](#eq-18.47).

<a id="s-18-6-2"></a>

**18.6.2 Integration**

<sup>[▶ 1:05:20](https://www.youtube.com/watch?v=pRmAa-UyVg8&t=3920s)</sup>

To be able to do path integrals we need to integrate over such objects. Integration is not as intuitive as differentiation, where one can just take the derivative: for integration we have to specify the rules. The idea is to take the standard rules of integration and apply them to this case. We require two rules.

**Rule (1): integration is linear.** For two functions $`f ( \theta )`$ and $`g ( \theta )`$,

<a id="eq-18.48"></a>

```math
\int d \theta \, \bigl( f ( \theta ) \, a + g ( \theta ) \, b \bigr) = \left( \int d \theta \, f ( \theta ) \right) a + \left( \int d \theta \, g ( \theta ) \right) b , \qquad \text{(18.48)}
```

where $`a`$ and $`b`$ are some numbers. They can be ordinary c-numbers, and they can also be Grassmann numbers, which anticommute. They are constants, so they can be taken outside the integral.

**Rule (2): the integral of a total derivative is zero,**

<a id="eq-18.49"></a>

```math
\int d \theta \, \frac{\partial}{\partial \theta} f ( \theta ) = 0 . \qquad \text{(18.49)}
```

It turns out that these two conditions are enough to fix the integral.

Let us see what they tell us. Since $`\partial f / \partial \theta = f_{1}`$, rule (2) says that $`\int d \theta \, f_{1} = 0`$; and since $`f_{1}`$ is a c-number, we can take it outside the integral:

<a id="eq-18.50"></a>

```math
\int d \theta \, f_{1} = \left( \int d \theta \, 1 \right) f_{1} = 0 \quad \Longrightarrow \quad \int d \theta \, 1 = 0 . \qquad \text{(18.50)}
```

So the integral of any constant is zero. Call this property (3); it follows from (1) and (2).

Now use $`f ( \theta ) = f_{0} + f_{1} \theta`$. By rule (1) the constants can be taken outside, and by (3) the term with $`f_{0}`$ vanishes, so only the second term is left:

<a id="eq-18.51"></a>

```math
\int d \theta \, f ( \theta ) = \int d \theta \, ( f_{0} + f_{1} \theta ) = f_{1} \int d \theta \, \theta . \qquad \text{(18.51)}
```

If we fix the value of this one object, we have fixed the integral completely. It is determined only up to a constant, and we just define it to be $`1`$:

<a id="eq-18.52"></a>

```math
\int d \theta \, \theta \equiv 1 . \qquad \text{(18.52)}
```

That fully specifies the rule, and we conclude

<a id="eq-18.53"></a>

```math
\int d \theta \, f ( \theta ) = f_{1} = \frac{\partial}{\partial \theta} f ( \theta ) . \qquad \text{(18.53)}
```

This is the rule to remember. The story is a little funny: **the integral of a function is the same as its derivative.** If the calculus of ordinary variables were this simple, learning calculus would have been much easier.

From the questions:

- Ordinarily the integral of a total derivative is a boundary term, which need not vanish. Here there is no boundary: we do not know how to specify boundaries for $`\theta`$.
- What is the point of defining integration if it ends up being the same as the derivative? That is the case for a single variable. With several variables things are a little more intricate; but the integration rule is general and still applies.
- Why not define the integral as the inverse of the derivative? Because for these objects one no longer knows how to do that inverse operation; they are sufficiently weird.
- Why did Feynman not come up with this? To say "I have to use anticommuting objects" is not enough. One has to invent the whole calculus of such objects, and the question is how to invent it so that it is as natural as possible compared with the standard one. This set of rules seems to work very well. When we say that Feynman missed it, he did not miss a trivial idea: he missed a whole calculus.

<a id="s-18-6-3"></a>

**18.6.3 Remarks**

<sup>[▶ 1:14:39](https://www.youtube.com/watch?v=pRmAa-UyVg8&t=4479s)</sup>

**(1) Another Grassmann variable inside the integral.** Suppose $`\eta`$ is another Grassmann variable, and put it in front of $`f ( \theta )`$ under the integral. Since $`\eta`$ has nothing to do with $`\theta`$, we should be able to take it outside the integral. But different Grassmann variables anticommute: the rule is that when $`\eta`$ is taken out through $`d \theta`$, we get a minus sign,

<a id="eq-18.54"></a>

```math
\int d \theta \, \eta \, f ( \theta ) = - \eta \int d \theta \, f ( \theta ) = - f_{1} \, \eta . \qquad \text{(18.54)}
```

This rule is compatible with rule (1): one can also commute $`\eta`$ through $`f`$ inside the integral, to the right, and then use [(18.48)](#eq-18.48); the result is the same.

**(2) Change of variable.** Consider the integral of $`f ( a \theta )`$, where $`a`$ is just some ordinary number. Expanding, $`f ( a \theta ) = f_{0} + f_{1} a \theta`$, so the integral is $`f_{1} a`$. And $`f_{1}`$ is the integral of $`f`$ itself, in which the integration variable is a dummy variable that we can call $`\theta'`$:

<a id="eq-18.55"></a>

```math
\int d \theta \, f ( a \theta ) = f_{1} \, a = a \int d \theta' \, f ( \theta' ) . \qquad \text{(18.55)}
```

This is like a change of variable, $`\theta' = a \theta`$. Comparing the two sides, we see that under this change of variable

<a id="eq-18.56"></a>

```math
\theta' = a \theta , \qquad d \theta' = \frac{1}{a} \, d \theta . \qquad \text{(18.56)}
```

This is again opposite to the standard story, in which $`d \theta'`$ would be $`a \, d \theta`$.

From the questions: if $`\eta`$ anticommutes with $`d \theta`$, does $`\theta`$ also anticommute with $`d \theta`$? Yes, it does. But $`d \theta`$ and $`\theta`$ are two different objects that anticommute with each other ($`d \theta`$ stands for the infinitesimal variation of $`\theta`$, even though we cannot quantify what this infinitesimal variation means), so their product is not zero.

---

[← Lecture 17 Notes](20a-lecture-17-notes.md) · [Contents](00-contents.md) · [Lecture 18: transcript](21-lecture-18-discrete-symmetries.md) · [Lecture 19 Notes →](22a-lecture-19-notes.md)
